import { useState, useRef, useEffect, ReactNode } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { useConnectionStore } from '../stores/connection';

/**
 * zMUD 風格頂層選單列。
 *
 * 七大選單(zMUD 4.62 經典布局):
 * - 檔案(F)、編輯(E)、查看(V)、設定(S)、動作(A)、視窗(W)、說明(H)
 *
 * 互動行為(對齊 Windows 經典應用):
 * - 點選單名稱展開
 * - 滑鼠移到別的選單名稱會切換展開
 * - 點外面或按 Esc 收起
 * - 選項旁邊顯示快捷鍵
 * - disabled 選項顯示灰色
 *
 * Phase 1 W1 階段大部分選項是占位(disabled),W2~Phase 4 陸續啟用。
 */

interface MenuItem {
  label: string;
  shortcut?: string;
  onClick?: () => void | Promise<void>;
  disabled?: boolean;
  separator?: never;
}

interface Separator {
  separator: true;
  label?: never;
}

type MenuEntry = MenuItem | Separator;

interface Menu {
  /** 選單名稱(不含括號) */
  label: string;
  /** Alt 快捷鍵字母,用於底線標示 */
  hotkey: string;
  items: MenuEntry[];
}

interface Props {
  onOpenConnect: () => void;
}

export function MenuBar({ onOpenConnect }: Props) {
  const [openMenu, setOpenMenu] = useState<number | null>(null);
  const containerRef = useRef<HTMLDivElement>(null);
  const status = useConnectionStore((s) => s.status);
  const lastConnection = useConnectionStore((s) => s.lastConnection);
  const reconnect = useConnectionStore((s) => s.reconnect);

  const handleDisconnect = async () => {
    try {
      await invoke('mud_disconnect');
      useConnectionStore.setState({ status: 'disconnected' });
    } catch (err) {
      console.error('[MenuBar] disconnect failed:', err);
    }
  };

  const handleReconnect = () => {
    if (lastConnection) {
      void reconnect();
    } else {
      onOpenConnect();
    }
  };

  const menus: Menu[] = [
    {
      label: '檔案',
      hotkey: 'F',
      items: [
        {
          label: '連線精靈...',
          shortcut: 'Ctrl+W',
          onClick: onOpenConnect,
        },
        { label: '其他角色...', disabled: true },
        {
          label: '重新連線',
          shortcut: 'F5',
          onClick: handleReconnect,
          disabled: !lastConnection,
        },
        {
          label: '離線',
          shortcut: 'Ctrl+D',
          onClick: handleDisconnect,
          disabled: status !== 'connected',
        },
        { separator: true },
        { label: '新增記錄', disabled: true },
        { label: '追加記錄', disabled: true },
        { label: '記錄', disabled: true },
        { separator: true },
        { label: '列印設定...', disabled: true },
        { label: '列印', disabled: true },
        { separator: true },
        {
          label: '離開',
          shortcut: 'Alt+F4',
          onClick: () => window.close(),
        },
      ],
    },
    {
      label: '編輯',
      hotkey: 'E',
      items: [
        { label: '複製', shortcut: 'Ctrl+C', disabled: true },
        { label: '貼上', shortcut: 'Ctrl+V', disabled: true },
        { separator: true },
        { label: '尋找...', shortcut: 'Ctrl+F', disabled: true },
      ],
    },
    {
      label: '查看',
      hotkey: 'V',
      items: [
        { label: '工具列', disabled: true },
        { label: '狀態列', disabled: true },
        { separator: true },
        { label: '清除主視窗', disabled: true },
      ],
    },
    {
      label: '設定',
      hotkey: 'S',
      items: [
        { label: '別名...', disabled: true },
        { label: '變數...', disabled: true },
        { label: '路徑...', disabled: true },
        { label: '觸發器...', disabled: true },
        { label: '巨集...', disabled: true },
        { separator: true },
        { label: '色彩...', disabled: true },
        { label: '字型...', disabled: true },
        { separator: true },
        { label: '偏好設定...', disabled: true },
      ],
    },
    {
      label: '動作',
      hotkey: 'A',
      items: [
        { label: '執行腳本...', disabled: true },
        { label: '計時器...', disabled: true },
      ],
    },
    {
      label: '視窗',
      hotkey: 'W',
      items: [
        { label: '主視窗', disabled: true },
        { label: '新增子視窗...', disabled: true },
      ],
    },
    {
      label: '說明',
      hotkey: 'H',
      items: [
        { label: '關於 zMUD-NG' },
        { label: '查看文件...', disabled: true },
      ],
    },
  ];

  // 點外面收起選單
  useEffect(() => {
    const handleClickOutside = (e: MouseEvent) => {
      if (containerRef.current && !containerRef.current.contains(e.target as Node)) {
        setOpenMenu(null);
      }
    };
    if (openMenu !== null) {
      document.addEventListener('mousedown', handleClickOutside);
      return () => document.removeEventListener('mousedown', handleClickOutside);
    }
  }, [openMenu]);

  // Esc 收起選單
  useEffect(() => {
    const handleEsc = (e: KeyboardEvent) => {
      if (e.key === 'Escape' && openMenu !== null) {
        setOpenMenu(null);
      }
    };
    window.addEventListener('keydown', handleEsc);
    return () => window.removeEventListener('keydown', handleEsc);
  }, [openMenu]);

  const handleMenuItemClick = (item: MenuEntry) => {
    if ('separator' in item) return;
    if (item.disabled) return;
    if (item.onClick) {
      void item.onClick();
    }
    setOpenMenu(null);
  };

  /**
   * 將選單名稱中的 hotkey 字母加底線顯示(zMUD 經典做法)。
   * 例如 hotkey='F' → 「檔案(F)」其中 F 加底線。
   */
  const renderLabel = (label: string, hotkey: string): ReactNode => {
    return (
      <>
        {label}
        <span className="ml-0.5">
          (<span className="underline">{hotkey}</span>)
        </span>
      </>
    );
  };

  return (
    <div
      ref={containerRef}
      className="flex items-center bg-zinc-200 text-black border-b border-zinc-400 text-sm select-none relative"
    >
      {menus.map((menu, idx) => (
        <div key={menu.label} className="relative">
          <button
            className={`px-3 py-1 hover:bg-zinc-300 ${
              openMenu === idx ? 'bg-zinc-300' : ''
            }`}
            onClick={() => setOpenMenu(openMenu === idx ? null : idx)}
            onMouseEnter={() => {
              if (openMenu !== null) setOpenMenu(idx);
            }}
          >
            {renderLabel(menu.label, menu.hotkey)}
          </button>

          {openMenu === idx && (
            <div className="absolute top-full left-0 bg-zinc-100 border border-zinc-400 shadow-lg min-w-[200px] z-50">
              {menu.items.map((item, itemIdx) => {
                if ('separator' in item) {
                  return (
                    <div
                      key={itemIdx}
                      className="border-t border-zinc-300 my-1"
                    />
                  );
                }
                return (
                  <button
                    key={itemIdx}
                    className={`flex justify-between w-full px-4 py-1 text-left ${
                      item.disabled
                        ? 'text-zinc-400 cursor-default'
                        : 'hover:bg-blue-500 hover:text-white'
                    }`}
                    onClick={() => handleMenuItemClick(item)}
                    disabled={item.disabled}
                  >
                    <span>{item.label}</span>
                    {item.shortcut && (
                      <span className="ml-8 text-xs opacity-70">
                        {item.shortcut}
                      </span>
                    )}
                  </button>
                );
              })}
            </div>
          )}
        </div>
      ))}
    </div>
  );
}
