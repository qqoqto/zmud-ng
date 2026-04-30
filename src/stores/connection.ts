import { create } from 'zustand';
import { invoke } from '@tauri-apps/api/core';

export type ConnectionStatus = 'disconnected' | 'connecting' | 'connected';

interface LastConnection {
  host: string;
  port: number;
  encoding: string;
}

interface ConnectionState {
  status: ConnectionStatus;
  /** 最近一次連線參數,用於快速重連 */
  lastConnection: LastConnection | null;
  /**
   * 是否要回顯使用者輸入。
   * - true(預設): 一般模式,輸入框顯示打入的字
   * - false: 密碼模式(伺服器送了 IAC WILL ECHO),輸入框遮蔽
   *
   * 由 Rust 端透過 `mud:echo` 事件推送切換。
   */
  echoOn: boolean;
  setStatus: (s: ConnectionStatus) => void;
  setLastConnection: (c: LastConnection) => void;
  setEchoOn: (on: boolean) => void;
  /** 用上次的參數快速重連 */
  reconnect: () => Promise<void>;
}

export const useConnectionStore = create<ConnectionState>((set, get) => ({
  status: 'disconnected',
  lastConnection: null,
  echoOn: true,
  setStatus: (status) => set({ status }),
  setLastConnection: (lastConnection) => set({ lastConnection }),
  setEchoOn: (echoOn) => set({ echoOn }),
  reconnect: async () => {
    const last = get().lastConnection;
    if (!last) {
      console.warn('[reconnect] no previous connection');
      return;
    }
    set({ status: 'connecting', echoOn: true });
    try {
      await invoke('mud_connect', {
        host: last.host,
        port: last.port,
        encoding: last.encoding,
      });
      set({ status: 'connected' });
    } catch (err) {
      console.error('[reconnect] failed:', err);
      set({ status: 'disconnected' });
    }
  },
}));
