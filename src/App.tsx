import { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { Terminal } from './components/Terminal';
import { CommandLine } from './components/CommandLine';
import { ConnectionDialog } from './components/ConnectionDialog';
import { MenuBar } from './components/MenuBar';
import { useConnectionStore } from './stores/connection';

function App() {
  const [showConnectDialog, setShowConnectDialog] = useState(false);
  const status = useConnectionStore((s) => s.status);

  // 全域熱鍵:Ctrl+W 開連線對話框、Ctrl+D 離線
  useEffect(() => {
    const handleHotkey = async (e: KeyboardEvent) => {
      if (e.ctrlKey && (e.key === 'w' || e.key === 'W')) {
        e.preventDefault();
        setShowConnectDialog(true);
      } else if (e.ctrlKey && (e.key === 'd' || e.key === 'D')) {
        e.preventDefault();
        if (status === 'connected') {
          try {
            await invoke('mud_disconnect');
            useConnectionStore.setState({ status: 'disconnected' });
          } catch (err) {
            console.error('[App] disconnect failed:', err);
          }
        }
      }
    };
    window.addEventListener('keydown', handleHotkey);
    return () => window.removeEventListener('keydown', handleHotkey);
  }, [status]);

  return (
    <div className="flex flex-col h-screen w-screen bg-zinc-900 text-zinc-100">
      {/* zMUD 風格選單列 */}
      <MenuBar onOpenConnect={() => setShowConnectDialog(true)} />

      {/* 狀態列(暫放,日後會跟工具列圖示按鈕整合) */}
      <div className="flex items-center gap-2 px-2 py-1 border-b border-zinc-700 text-xs bg-zinc-800">
        <span className="font-semibold">zMUD-NG</span>
        <span className="text-zinc-500">v0.1.0 (Phase 1 W1)</span>
        <div className="flex-1" />
        <span>
          狀態:
          <span
            className={
              status === 'connected'
                ? 'text-green-400'
                : status === 'connecting'
                  ? 'text-yellow-400'
                  : 'text-zinc-500'
            }
          >
            {status === 'connected' ? '已連線' : status === 'connecting' ? '連線中' : '未連線'}
          </span>
        </span>
      </div>

      {/* 主視窗區 */}
      <div className="flex-1 overflow-hidden">
        <Terminal />
      </div>

      {/* 命令列 */}
      <CommandLine />

      {/* 連線對話框 */}
      {showConnectDialog && <ConnectionDialog onClose={() => setShowConnectDialog(false)} />}
    </div>
  );
}

export default App;
