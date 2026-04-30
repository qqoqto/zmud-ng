import { useState, useRef, useEffect, KeyboardEvent } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { useConnectionStore } from '../stores/connection';

/**
 * 命令列輸入。
 *
 * 功能:
 * - 上下鍵歷史(預設 100 條)
 * - Enter 送出
 * - 中文 IME 由瀏覽器 composition events 處理(Phase 1 W2 改為自繪候選窗)
 * - 密碼模式:當伺服器送 IAC WILL ECHO 時,輸入框自動切換為 password type 隱藏輸入
 * - F5 / Ctrl+R 全域快速重連(用上次的連線參數)
 *
 * Phase 1 W2 才做的事:
 * - 自繪 IME 候選窗
 * - Tab 自動完成
 * - 多行貼上保護
 */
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
      // payload: true = 一般模式, false = 密碼模式
      setEchoOn(event.payload);
    });
    return () => {
      unlisten.then((fn) => fn());
    };
  }, [setEchoOn]);

  // 監聽 Rust 端推送的連線狀態事件(主要是 disconnected)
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

  const handleKeyDown = async (e: KeyboardEvent<HTMLInputElement>) => {
    // IME 編輯中不處理上下鍵
    if (isComposing) return;

    if (e.key === 'Enter') {
      e.preventDefault();
      const cmd = value;
      // 密碼不存歷史
      if (cmd.length > 0 && echoOn) {
        setHistory((h) => {
          if (h[h.length - 1] === cmd) return h;
          const next = [...h, cmd];
          return next.length > 100 ? next.slice(next.length - 100) : next;
        });
      }
      setHistoryIdx(-1);
      setValue('');

      // 送給 Rust 端
      try {
        await invoke('mud_send', { input: cmd });
      } catch (err) {
        console.error('[CommandLine] mud_send failed:', err);
        // 送失敗多半是連線已斷,主動標記
        useConnectionStore.setState({ status: 'disconnected' });
      }
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      // 密碼模式不允許讀歷史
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
          onCompositionStart={() => setIsComposing(true)}
          onCompositionEnd={() => setIsComposing(false)}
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
