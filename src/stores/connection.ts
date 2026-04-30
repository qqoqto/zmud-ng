import { create } from 'zustand';

export type ConnectionStatus = 'disconnected' | 'connecting' | 'connected';

interface ConnectionState {
  status: ConnectionStatus;
  host: string | null;
  port: number | null;
  encoding: string;
  setStatus: (s: ConnectionStatus) => void;
  setConnection: (host: string, port: number, encoding: string) => void;
}

export const useConnectionStore = create<ConnectionState>((set) => ({
  status: 'disconnected',
  host: null,
  port: null,
  encoding: 'big5',
  setStatus: (status) => set({ status }),
  setConnection: (host, port, encoding) => set({ host, port, encoding }),
}));
