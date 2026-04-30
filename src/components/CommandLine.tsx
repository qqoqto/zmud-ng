import { useState, useRef, useEffect, KeyboardEvent } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { useConnectionStore } from '../stores/connection';

/**
 * 命令列輸入。
 *
 * Phase 1 W1 的範圍:
 * - 上下鍵歷史(預設 100 條)
 * - Enter 送出
 * - 中文 IME 由瀏覽器原生 composition 處理(候選窗位置由 Tauri WebView 決定)
 *
 * Phase 1 W2 才做的事:
 * - 自繪 IME 候選窗(完全繞過 WebView IME)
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

  useEffect(() => {
    inputRef.current?.focus();
  }, []);

  const handleKeyDown = async (e: KeyboardEvent<HTMLInputElement>) => {
    // IME 編輯中不處理上下鍵
    if (isComposing) return;

    if (e.key === 'Enter') {
      e.preventDefault();
      const cmd = value;
      if (cmd.length > 0) {
        // 加入歷史(去重連續相同)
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
      }
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      if (history.length === 0) return;
      const idx = historyIdx === -1 ? history.length - 1 : Math.max(0, historyIdx - 1);
      setHistoryIdx(idx);
      setValue(history[idx]);
    } else if (e.key === 'ArrowDown') {
      e.preventDefault();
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
        <span className="text-zinc-500 text-sm">&gt;</span>
        <input
          ref={inputRef}
          type="text"
          className="flex-1 bg-transparent outline-none font-cjk text-base"
          value={value}
          onChange={(e) => setValue(e.target.value)}
          onKeyDown={handleKeyDown}
          onCompositionStart={() => setIsComposing(true)}
          onCompositionEnd={() => setIsComposing(false)}
          placeholder={status === 'connected' ? '輸入命令...' : '尚未連線'}
          disabled={status !== 'connected'}
          autoFocus
        />
      </div>
    </div>
  );
}
