import { useEffect, useRef } from 'react';
import { Terminal as XTerm } from '@xterm/xterm';
import { FitAddon } from '@xterm/addon-fit';
import { WebglAddon } from '@xterm/addon-webgl';
import { SearchAddon } from '@xterm/addon-search';
import '@xterm/xterm/css/xterm.css';
import { listen } from '@tauri-apps/api/event';
import { invoke } from '@tauri-apps/api/core';

/**
 * 主視窗終端機。
 *
 * 設計重點:
 * - 文字串流不經過 React。Rust 端透過 Tauri event 推送已處理的文字段(含 ANSI),
 *   我們直接呼叫 term.write() 餵給 xterm.js。React 不參與 re-render。
 * - WebGL renderer 加速,但延後到下一個 frame 才掛,避免 RenderService race。
 * - CJK 寬字元由 xterm.js 內建支援。
 * - 預設 10000 行 scrollback。
 * - 視窗 resize 時透過 NAWS 通知伺服器(W2 加入)。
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
      allowProposedApi: true,
    });

    const fitAddon = new FitAddon();
    const searchAddon = new SearchAddon();
    term.loadAddon(fitAddon);
    term.loadAddon(searchAddon);

    term.open(containerRef.current);
    fitAddon.fit();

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

    /** Throttle 用:避免拖視窗時瘋狂送 NAWS */
    let resizeTimer: number | null = null;
    const handleResize = () => {
      fitAddon.fit();
      // 200ms throttle:拖動視窗時最後一次的尺寸送出
      if (resizeTimer !== null) window.clearTimeout(resizeTimer);
      resizeTimer = window.setTimeout(() => {
        const cols = term.cols;
        const rows = term.rows;
        invoke('mud_resize', { cols, rows }).catch((err) => {
          // 沒連線時 mud_resize 可能 noop,不算錯誤
          console.debug('[Terminal] mud_resize:', err);
        });
      }, 200);
    };
    window.addEventListener('resize', handleResize);

    // 初始 NAWS:Terminal 一掛上就送一次當前尺寸(連線當下可能還沒連,Rust 端會 noop)
    const initialResizeId = window.setTimeout(() => {
      invoke('mud_resize', { cols: term.cols, rows: term.rows }).catch(() => {});
    }, 100);

    const unlistenOutput = listen<string>('mud:output', (event) => {
      term.write(event.payload);
    });

    term.writeln('\x1b[32m=== zMUD-NG v0.1.0 ===\x1b[0m');
    term.writeln('');
    term.writeln('Phase 1 W2 — Telnet/IME 打磨中');
    term.writeln('點選右上角「連線」開始,或按 F5 重連最近連線。');
    term.writeln('');

    return () => {
      cancelAnimationFrame(rafId);
      if (resizeTimer !== null) window.clearTimeout(resizeTimer);
      window.clearTimeout(initialResizeId);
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
