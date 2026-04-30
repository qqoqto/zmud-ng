import { useState } from 'react';
import { Terminal } from './components/Terminal';
import { CommandLine } from './components/CommandLine';
import { ConnectionDialog } from './components/ConnectionDialog';
import { useConnectionStore } from './stores/connection';

function App() {
  const [showConnectDialog, setShowConnectDialog] = useState(false);
  const status = useConnectionStore((s) => s.status);

  return (
    <div className="flex flex-col h-screen w-screen bg-zinc-900 text-zinc-100">
      {/* 頂部選單列(Phase 2 才會做完整選單,目前先放最小化版本) */}
      <div className="flex items-center gap-2 px-2 py-1 border-b border-zinc-700 text-sm">
        <span className="font-semibold">zMUD-NG</span>
        <span className="text-zinc-500">v0.1.0 (Phase 1 W1)</span>
        <div className="flex-1" />
        <button
          className="px-2 py-1 hover:bg-zinc-700 rounded"
          onClick={() => setShowConnectDialog(true)}
          disabled={status === 'connected'}
        >
          連線
        </button>
        <span className="text-xs">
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
