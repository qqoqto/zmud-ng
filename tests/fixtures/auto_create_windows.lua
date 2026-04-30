-- 自動建立擷取視窗
registerAnonymousEventHandler("sysConnectionEvent", function()
    openUserWindow("國家頻道")
    openUserWindow("Tell訊息")
    openUserWindow("訓練廳紀錄")
end)
