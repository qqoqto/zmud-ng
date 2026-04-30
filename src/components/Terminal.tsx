import { useEffect, useRef } from 'react';
import { Terminal as XTerm } from '@xterm/xterm';
import { FitAddon } from '@xterm/addon-fit';
import { WebglAddon } from '@xterm/addon-webgl';
import { SearchAddon } from '@xterm/addon-search';
import '@xterm/xterm/css/xterm.css';
import { listen } from '@tauri-apps/api/event';

/**
 * 主視窗終端機。
 *
 * 設計重點:
 * - 文字串流不經過 React。Rust 端透過 Tauri event 推送已處理的文字段(含 ANSI),
 *   我們直接呼叫 term.write() 餵給 xterm.js。React 不參與 re-render。
 * - WebGL renderer 加速,但延後到下一個 frame 才掛,避免 RenderService race。
 * - CJK 寬字元由 xterm.js 內建支援。
 * - 預設 10000 行 scrollback。
 */
export function Terminal() {
  const containerRef = useRef<HTMLDivElement>(null);
  const termRef = useRef<XTerm | null>(null);
  const fitRef = useRef<FitAddon | null>(null);

  useEffect(() => {
    if (!containerRef.current) return;

    const term = new XTerm({
      fontFamily: '細明體, PMingLiU, Consolas, monospace',
      fontSize: 14,
      lineHeight: 1.2,
      scrollback: 10000,
      cursorBlink: true,
      cursorStyle: 'block',
      theme: {
        background: '#1a1a1a',
        foreground: '#e0e0e0',
        cursor: '#ffffff',
        selectionBackground: '#4a90e2',
        // ANSI 16 色標準調色盤(後續可從 profile theme 覆寫)
        black: '#000000',
        red: '#cc0000',
        green: '#4e9a06',
        yellow: '#c4a000',
        blue: '#3465a4',
        magenta: '#75507b',
        cyan: '#06989a',
        white: '#d3d7cf',
        brightBlack: '#555753',
        brightRed: '#ef2929',
        brightGreen: '#8ae234',
        brightYellow: '#fce94f',
        brightBlue: '#729fcf',
        brightMagenta: '#ad7fa8',
        brightCyan: '#34e2e2',
        brightWhite: '#eeeeec',
      },
      // CJK 寬字元支援(xterm 5.x 預設開啟,留參考)
      allowProposedApi: true,
    });

    const fitAddon = new FitAddon();
    const searchAddon = new SearchAddon();
    term.loadAddon(fitAddon);
    term.loadAddon(searchAddon);

    term.open(containerRef.current);
    fitAddon.fit();

    // WebGL renderer 延到下一個 frame 才掛,避免 RenderService 還沒就緒導致
    // viewport.syncScrollArea 讀到 undefined dimensions 而炸掉。
    // Phase 4 才會做 WebGL → Canvas 自動 fallback。
    let webglAddon: WebglAddon | null = null;
    const rafId = requestAnimationFrame(() => {
      try {
        webglAddon = new WebglAddon();
        term.loadAddon(webglAddon);
      } catch (e) {
        console.warn('[Terminal] WebGL addon failed, using default renderer:', e);
      }
    });

    termRef.current = term;
    fitRef.current = fitAddon;

    // 視窗 resize 時重新 fit
    const handleResize = () => {
      fitAddon.fit();
      // 通知 Rust 端視窗大小,讓它送 NAWS 給 MUD
      const cols = term.cols;
      const rows = term.rows;
      // TODO Phase 1 W2: invoke('mud_resize', { cols, rows });
      void cols;
      void rows;
    };
    window.addEventListener('resize', handleResize);

    // 監聽 Rust 端推送的文字(來自 mud:output 事件)
    const unlistenOutput = listen<string>('mud:output', (event) => {
      term.write(event.payload);
    });

    // 開機提示文字
    term.writeln('\x1b[32m=== zMUD-NG v0.1.0 ===\x1b[0m');
    term.writeln('');
    term.writeln('Phase 1 W1 開發版 — Telnet + 中文支援建構中');
    term.writeln('點選右上角「連線」開始。');
    term.writeln('');

    return () => {
      cancelAnimationFrame(rafId);
      window.removeEventListener('resize', handleResize);
      unlistenOutput.then((fn) => fn());
      if (webglAddon) {
        webglAddon.dispose();
      }
      term.dispose();
      termRef.current = null;
    };
  }, []);

  return <div ref={containerRef} className="w-full h-full bg-zinc-900" />;
}
