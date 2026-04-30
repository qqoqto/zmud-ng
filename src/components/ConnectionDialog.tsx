import { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { useConnectionStore } from '../stores/connection';

interface Props {
  onClose: () => void;
}

const ENCODING_OPTIONS = [
  { value: 'big5', label: 'BIG5(繁中,KK 等台灣 MUD)' },
  { value: 'utf-8', label: 'UTF-8' },
  { value: 'gb18030', label: 'GB18030(簡中)' },
];

export function ConnectionDialog({ onClose }: Props) {
  const lastConnection = useConnectionStore((s) => s.lastConnection);
  const [host, setHost] = useState(lastConnection?.host ?? 'kk.muds.idv.tw');
  const [port, setPort] = useState(String(lastConnection?.port ?? 4000));
  const [encoding, setEncoding] = useState(lastConnection?.encoding ?? 'big5');
  const [error, setError] = useState<string | null>(null);
  const setStatus = useConnectionStore((s) => s.setStatus);
  const setLastConnection = useConnectionStore((s) => s.setLastConnection);

  const handleConnect = async () => {
    setError(null);
    setStatus('connecting');
    const portNum = parseInt(port, 10);
    if (Number.isNaN(portNum) || portNum < 1 || portNum > 65535) {
      setError('連接埠必須是 1~65535 的數字');
      setStatus('disconnected');
      return;
    }
    try {
      await invoke('mud_connect', { host, port: portNum, encoding });
      setStatus('connected');
      // 記錄這次連線參數,供 F5 / 重連按鈕使用
      setLastConnection({ host, port: portNum, encoding });
      onClose();
    } catch (err) {
      setStatus('disconnected');
      setError(String(err));
    }
  };

  return (
    <div className="fixed inset-0 bg-black/60 flex items-center justify-center z-50">
      <div className="bg-zinc-800 border border-zinc-600 rounded-lg p-6 w-96 shadow-2xl">
        <h2 className="text-lg font-semibold mb-4">連線到 MUD</h2>

        <div className="space-y-3">
          <div>
            <label className="block text-sm text-zinc-400 mb-1">主機</label>
            <input
              className="w-full bg-zinc-900 border border-zinc-600 rounded px-2 py-1 outline-none focus:border-blue-500"
              value={host}
              onChange={(e) => setHost(e.target.value)}
              autoFocus
            />
          </div>

          <div>
            <label className="block text-sm text-zinc-400 mb-1">連接埠</label>
            <input
              className="w-full bg-zinc-900 border border-zinc-600 rounded px-2 py-1 outline-none focus:border-blue-500"
              value={port}
              onChange={(e) => setPort(e.target.value)}
            />
          </div>

          <div>
            <label className="block text-sm text-zinc-400 mb-1">編碼</label>
            <select
              className="w-full bg-zinc-900 border border-zinc-600 rounded px-2 py-1 outline-none focus:border-blue-500"
              value={encoding}
              onChange={(e) => setEncoding(e.target.value)}
            >
              {ENCODING_OPTIONS.map((opt) => (
                <option key={opt.value} value={opt.value}>
                  {opt.label}
                </option>
              ))}
            </select>
          </div>
        </div>

        {error && <div className="mt-3 text-red-400 text-sm">{error}</div>}

        <div className="flex gap-2 justify-end mt-5">
          <button
            className="px-4 py-1.5 hover:bg-zinc-700 rounded"
            onClick={onClose}
          >
            取消
          </button>
          <button
            className="px-4 py-1.5 bg-blue-600 hover:bg-blue-500 rounded"
            onClick={handleConnect}
          >
            連線
          </button>
        </div>
      </div>
    </div>
  );
}
