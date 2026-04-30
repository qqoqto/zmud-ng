import { useState, useRef, useEffect, KeyboardEvent, ClipboardEvent, CompositionEvent } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { useConnectionStore } from '../stores/connection';

/**
 * 命令列輸入。
 *
 * W2 修正(此版本):
 * - **IME 吃字 fix #1**:composition 期間 Enter / 上下鍵 全部不處理,等選字完成。
 * - **IME 吃字 fix #2**:Enter 送出時直接讀 input.value(DOM),不依賴 React state,
 *   避免 composition 結束瞬間 state 還沒同步的 race condition。
 * - **多行貼上保護**:貼上 > 3 行時跳確認,確認後逐行送(間隔 100ms)。
 *
 * 既有功能:
 * - 上下鍵歷史(預設 100 條)
 * - 密碼模式自動切換(IAC WILL ECHO)
 * - F5 / Ctrl+R 全域熱鍵快速重連
 * - 連線斷線狀態自動同步
 *
 * 註:IME 候選窗位置(set_ime_position)目前 Tauri 2 stable API 未公開,先不做。
 * 等 Tauri 把這個 API 從 runtime 層 expose 出來後再加回。
 */

const MULTILINE_PASTE_THRESHOLD = 3;
const MULTILINE_PASTE_INTERVAL_MS = 100;

export function CommandLine() {
  const [value, setValue] = useState('');
  const [history, setHistory] = useState<string[]>([]);
  const [historyIdx, setHistoryIdx] = useState(-1);
  const [isComposing, setIsComposing] = useState(false);
  const inputRef = useRef<HTMLInputElement>(null);
  const status = useConnectionStore((s) => s.status);
  const echoOn = useConnectionStore((s) => s.echoOn);
  const setEchoOn = useConnectionStore((s) => s.setEchoOn);
  const reconnect = useConnectionStore((s) => s.reconnect);
  const lastConnection = useConnectionStore((s) => s.lastConnection);

  useEffect(() => {
    inputRef.current?.focus();
  }, []);

  // 監聽 Rust 端的 echo 切換事件(IAC WILL/WONT ECHO)
  useEffect(() => {
    const unlisten = listen<boolean>('mud:echo', (event) => {
      setEchoOn(event.payload);
    });
    return () => {
      unlisten.then((fn) => fn());
    };
  }, [setEchoOn]);

  // 監聽 Rust 端推送的連線狀態事件
  useEffect(() => {
    const unlisten = listen<string>('mud:status', (event) => {
      if (event.payload === 'disconnected') {
        useConnectionStore.setState({ status: 'disconnected' });
      }
    });
    return () => {
      unlisten.then((fn) => fn());
    };
  }, []);

  // 連線狀態變回 disconnected 時恢復一般模式
  useEffect(() => {
    if (status === 'disconnected' && !echoOn) {
      setEchoOn(true);
    }
  }, [status, echoOn, setEchoOn]);

  // F5 / Ctrl+R 全域熱鍵:快速重連
  useEffect(() => {
    const handleGlobalKey = (e: globalThis.KeyboardEvent) => {
      const isReconnect =
        e.key === 'F5' || (e.ctrlKey && (e.key === 'r' || e.key === 'R'));
      if (isReconnect) {
        e.preventDefault();
        if (lastConnection) {
          void reconnect();
        }
      }
    };
    window.addEventListener('keydown', handleGlobalKey);
    return () => window.removeEventListener('keydown', handleGlobalKey);
  }, [reconnect, lastConnection]);

  const handleCompositionStart = (_e: CompositionEvent<HTMLInputElement>) => {
    setIsComposing(true);
  };

  const handleCompositionEnd = (_e: CompositionEvent<HTMLInputElement>) => {
    setIsComposing(false);
  };

  /** 真正送出命令的核心邏輯 */
  const sendCommand = async (cmd: string) => {
    // 密碼不存歷史(且不關心歷史)
    if (cmd.length > 0 && echoOn) {
      setHistory((h) => {
        if (h[h.length - 1] === cmd) return h;
        const next = [...h, cmd];
        return next.length > 100 ? next.slice(next.length - 100) : next;
      });
    }
    setHistoryIdx(-1);
    setValue('');
    if (inputRef.current) inputRef.current.value = '';

    try {
      await invoke('mud_send', { input: cmd });
    } catch (err) {
      console.error('[CommandLine] mud_send failed:', err);
      useConnectionStore.setState({ status: 'disconnected' });
    }
  };

  const handleKeyDown = async (e: KeyboardEvent<HTMLInputElement>) => {
    // === IME 吃字 fix #1:composition 期間任何按鍵都不處理 ===
    // 包括 Enter:讓 IME 把候選字確認、composition 結束後,使用者再按一次 Enter 才送出
    // 這是 Word、VS Code、Chrome 等所有現代軟體的標準行為
    if (isComposing || e.nativeEvent.isComposing) {
      return;
    }

    if (e.key === 'Enter') {
      e.preventDefault();
      // === IME 吃字 fix #2:從 DOM 直接讀,避免 React state 同步延遲 ===
      const cmd = inputRef.current?.value ?? value;
      await sendCommand(cmd);
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      if (!echoOn) return;
      if (history.length === 0) return;
      const idx = historyIdx === -1 ? history.length - 1 : Math.max(0, historyIdx - 1);
      setHistoryIdx(idx);
      setValue(history[idx]);
    } else if (e.key === 'ArrowDown') {
      e.preventDefault();
      if (!echoOn) return;
      if (historyIdx === -1) return;
      const idx = historyIdx + 1;
      if (idx >= history.length) {
        setHistoryIdx(-1);
        setValue('');
      } else {
        setHistoryIdx(idx);
        setValue(history[idx]);
      }
    }
  };

  /** 多行貼上保護 */
  const handlePaste = async (e: ClipboardEvent<HTMLInputElement>) => {
    const text = e.clipboardData.getData('text');
    const lines = text.split(/\r?\n/);
    while (lines.length > 0 && lines[lines.length - 1] === '') lines.pop();

    if (lines.length <= MULTILINE_PASTE_THRESHOLD) {
      return;
    }

    e.preventDefault();
    const ok = window.confirm(
      `你貼上了 ${lines.length} 行。確定要全部送給遊戲嗎?\n\n` +
        `預覽:\n${lines.slice(0, 3).join('\n')}\n...`
    );
    if (!ok) return;

    for (let i = 0; i < lines.length; i++) {
      await sendCommand(lines[i]);
      if (i < lines.length - 1) {
        await new Promise((res) => setTimeout(res, MULTILINE_PASTE_INTERVAL_MS));
      }
    }
  };

  return (
    <div className="border-t border-zinc-700 bg-zinc-800 px-2 py-1">
      <div className="flex items-center gap-2">
        <span className="text-zinc-500 text-sm">{echoOn ? '>' : '🔒'}</span>
        <input
          ref={inputRef}
          type={echoOn ? 'text' : 'password'}
          className="flex-1 bg-transparent outline-none font-cjk text-base disabled:text-zinc-600"
          value={value}
          onChange={(e) => setValue(e.target.value)}
          onKeyDown={handleKeyDown}
          onPaste={handlePaste}
          onCompositionStart={handleCompositionStart}
          onCompositionEnd={handleCompositionEnd}
          disabled={status !== 'connected'}
          autoComplete="off"
          autoCorrect="off"
          autoCapitalize="off"
          spellCheck={false}
          autoFocus
        />
      </div>
    </div>
  );
}
