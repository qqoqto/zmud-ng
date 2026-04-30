-- Eira 自動 castall + 打怪腳本 v27
-- 排除發呆中的玩家

function startEiraBot()
    stopEiraBot()
    eiraRunning = true
    eiraPhase = 0
    eiraCastRequested = false
    eiraShieldGone = false
    eiraTriggers = {}
    eiraTimers = {}
    eiraRoomCheck = false
    eiraFoundMPFull = false
    eiraFoundOtherPlayer = false

    function eiraClearTimers()
        if eiraTimers then
            for _, id in ipairs(eiraTimers) do
                pcall(function() killTimer(id) end)
            end
        end
        eiraTimers = {}
    end

    function eiraSendChain(cmds)
        for i, cmd in ipairs(cmds) do
            local tid = tempTimer((i-1) * 2, function()
                if eiraRunning then
                    send(cmd)
                end
            end)
            table.insert(eiraTimers, tid)
        end
    end

    function eiraDelayCmd(delay, cmd)
        local tid = tempTimer(delay, function()
            if eiraRunning then
                send(cmd)
            end
        end)
        table.insert(eiraTimers, tid)
    end

    function eiraReturnToBase()
        eiraClearTimers()
        eiraPhase = 0
        eiraCastRequested = false
        eiraShieldGone = false
        disableTimer("look")
        cecho("\n<yellow>[Eira] 回訓練廳等 castall (look timer 已關閉)\n")
        send("recall")
        eiraDelayCmd(6, "up")
        local tid = tempTimer(8, function()
            if eiraRunning then
                startLookCapture()
                send("look")
            end
        end)
        table.insert(eiraTimers, tid)
    end

    function eiraShieldGoneReturn()
        disableTimer("look")
        eiraSendChain({"get all from corpse", "purify"})
        eiraDelayCmd(4, "recall")
        eiraDelayCmd(10, "up")
        local tid = tempTimer(12, function()
            if eiraRunning then
                startLookCapture()
                send("look")
            end
            eiraPhase = 0
            eiraCastRequested = false
            eiraShieldGone = false
        end)
        table.insert(eiraTimers, tid)
    end

    local t_exit = tempTrigger("這裡明顯的出口是 up 和 down", function()
        if eiraRunning and eiraPhase == 0 and not eiraCastRequested then
            eiraRoomCheck = true
            eiraFoundMPFull = false
            eiraFoundOtherPlayer = false
            local tid = tempTimer(3, function()
                if eiraRoomCheck then
                    eiraRoomCheck = false
                    if eiraFoundMPFull and not eiraFoundOtherPlayer then
                        eiraCastRequested = true
                        cecho("\n<green>[Eira] ONE MP FULL 且沒有其他玩家，開始 castall\n")
                        send("tell one castall")
                    elseif eiraFoundMPFull and eiraFoundOtherPlayer then
                        cecho("\n<yellow>[Eira] ONE MP FULL 但有其他玩家排隊，60秒後重新檢查...\n")
                        local retid = tempTimer(60, function()
                            if eiraRunning and eiraPhase == 0 and not eiraCastRequested then
                                startLookCapture()
                                send("look")
                            end
                        end)
                        table.insert(eiraTimers, retid)
                    elseif not eiraFoundMPFull then
                        cecho("\n<yellow>[Eira] ONE 尚未 MP FULL，60秒後重新檢查...\n")
                        local retid = tempTimer(60, function()
                            if eiraRunning and eiraPhase == 0 and not eiraCastRequested then
                                startLookCapture()
                                send("look")
                            end
                        end)
                        table.insert(eiraTimers, retid)
                    end
                end
            end)
            table.insert(eiraTimers, tid)
        end
    end)
    table.insert(eiraTriggers, t_exit)

    local t_mpfull = tempTrigger("「MP FULL」ＯＮＥ", function()
        if eiraRoomCheck then eiraFoundMPFull = true end
    end)
    table.insert(eiraTriggers, t_mpfull)

    local t_player = tempRegexTrigger("^  .+\\(.+\\).*$", function()
        if eiraRoomCheck then
            if not line:find("Cast Team") and
               not line:find("MP FULL") and
               not line:find("CAST ING") and
               not line:find("冥思 ING") and
               not line:find("ＯＮＥ") and
               not line:find("發呆中") then
                eiraFoundOtherPlayer = true
                cecho("\n<yellow>[Eira] 偵測到其他玩家: " .. line .. "\n")
            end
        end
    end)
    table.insert(eiraTriggers, t_player)

    local t1a = tempTrigger("目前法力已補滿", function()
        if eiraRunning and eiraPhase == 0 and not eiraCastRequested then
            eiraCastRequested = true
            cecho("\n<green>[Eira] 法力補滿，開始 castall\n")
            send("tell one castall")
        end
    end)
    table.insert(eiraTriggers, t1a)

    local t2 = tempTrigger("【eira】 castall over", function()
        if eiraRunning then
            eiraPhase = 1
            eiraShieldGone = false
            eiraRoomCheck = false
            eiraClearTimers()
            enableTimer("look")
            cecho("\n<green>[Eira] castall 完成，移動到 Quiver (look timer 已開啟)\n")
            eiraSendChain({"down", "north", "east", "east", "east", "east", "east"})
            eiraDelayCmd(14, "px")
            eiraDelayCmd(20, "north")
            local tid = tempTimer(22, function()
                if eiraRunning then
                    eiraPhase = 2
                    send("kill quiver")
                end
            end)
            table.insert(eiraTimers, tid)
        end
    end)
    table.insert(eiraTriggers, t2)

    local t3 = tempTrigger("奎弗死了", function()
        if eiraRunning and eiraPhase == 2 then
            eiraClearTimers()
            if eiraShieldGone then
                cecho("\n<yellow>[Eira] Quiver 已擊殺，魔法盾已消失，回訓練廳\n")
                eiraShieldGoneReturn()
            else
                eiraPhase = 3
                cecho("\n<green>[Eira] Quiver 已擊殺，移動到 Miller\n")
                eiraSendChain({"get all from corpse", "purify", "north", "east", "north", "kill miller"})
            end
        end
    end)
    table.insert(eiraTriggers, t3)

    local t4 = tempTrigger("米勒死了", function()
        if eiraRunning and eiraPhase == 3 then
            eiraClearTimers()
            if eiraShieldGone then
                cecho("\n<yellow>[Eira] Miller 已擊殺，魔法盾已消失，回訓練廳\n")
                eiraShieldGoneReturn()
            else
                eiraPhase = 4
                cecho("\n<green>[Eira] Miller 已擊殺，移動到 Pigeon\n")
                eiraSendChain({"get all from corpse", "purify", "south", "east", "east", "kill pigeon"})
            end
        end
    end)
    table.insert(eiraTriggers, t4)

    local t5 = tempTrigger("鴿子死了", function()
        if eiraRunning and eiraPhase == 4 then
            eiraClearTimers()
            if eiraShieldGone then
                cecho("\n<yellow>[Eira] Pigeon 已擊殺，魔法盾已消失，回訓練廳\n")
                eiraShieldGoneReturn()
            else
                eiraPhase = 5
                cecho("\n<green>[Eira] Pigeon 已擊殺，打 Idyllic\n")
                eiraSendChain({"get all from corpse", "purify", "kill idyllic"})
            end
        end
    end)
    table.insert(eiraTriggers, t5)

    local t6 = tempTrigger("愛迪利克死了", function()
        if eiraRunning and eiraPhase == 5 then
            eiraClearTimers()
            if eiraShieldGone then
                cecho("\n<yellow>[Eira] Idyllic 已擊殺，魔法盾已消失，回訓練廳\n")
                eiraShieldGoneReturn()
            else
                eiraPhase = 6
                cecho("\n<green>[Eira] Idyllic 已擊殺，移動到 Colchicum\n")
                eiraSendChain({"get all from corpse", "purify", "west", "south", "kill colchicum"})
            end
        end
    end)
    table.insert(eiraTriggers, t6)

    local t7 = tempTrigger("可綺死了", function()
        if eiraRunning and eiraPhase == 6 then
            eiraClearTimers()
            if eiraShieldGone then
                cecho("\n<yellow>[Eira] Colchicum 已擊殺，魔法盾已消失，回訓練廳\n")
                eiraShieldGoneReturn()
            else
                eiraPhase = 7
                cecho("\n<green>[Eira] Colchicum 已擊殺，移動到 Giselle\n")
                eiraSendChain({"get all from corpse", "purify", "north", "west", "north", "up", "kill giselle"})
            end
        end
    end)
    table.insert(eiraTriggers, t7)

    local t8 = tempTrigger("吉賽兒死了", function()
        if eiraRunning and eiraPhase == 7 then
            eiraClearTimers()
            if eiraShieldGone then
                cecho("\n<yellow>[Eira] Giselle 已擊殺，魔法盾已消失，回訓練廳\n")
                eiraShieldGoneReturn()
            else
                eiraPhase = 8
                cecho("\n<green>[Eira] Giselle 已擊殺，移動到 Shinny\n")
                eiraSendChain({"get all from corpse", "purify", "down", "south", "east", "east", "east", "kill shinny"})
            end
        end
    end)
    table.insert(eiraTriggers, t8)

    local t9 = tempTrigger("颸妮死了", function()
        if eiraRunning and eiraPhase == 8 then
            eiraClearTimers()
            if eiraShieldGone then
                cecho("\n<yellow>[Eira] Shinny 已擊殺，魔法盾已消失，回訓練廳\n")
                eiraShieldGoneReturn()
            else
                eiraPhase = 9
                cecho("\n<green>[Eira] Shinny 已擊殺，移動到 Stoney\n")
                eiraSendChain({"get all from corpse", "purify", "west", "west", "west", "kill stoney"})
            end
        end
    end)
    table.insert(eiraTriggers, t9)

    local t10 = tempTrigger("史東利死了", function()
        if eiraRunning and eiraPhase == 9 then
            eiraPhase = 10
            eiraClearTimers()
            disableTimer("look")
            cecho("\n<green>[Eira] Stoney 已擊殺！賣東西存錢中 (look timer 已關閉)\n")
            eiraSendChain({"get all from corpse", "purify"})
            eiraDelayCmd(4, "recall")
            eiraDelayCmd(10, "north")
            eiraDelayCmd(12, "east")
            eiraDelayCmd(14, "east")
            eiraDelayCmd(16, "east")
            eiraDelayCmd(18, "south")
            eiraDelayCmd(20, "south")
            eiraDelayCmd(22, "south")
            eiraDelayCmd(24, "south")
            eiraDelayCmd(26, "east")
            eiraDelayCmd(28, "sell all")
            eiraDelayCmd(30, "west")
            eiraDelayCmd(32, "north")
            eiraDelayCmd(34, "east")
            eiraDelayCmd(36, "sc")
        end
    end)
    table.insert(eiraTriggers, t10)

    local t10b = tempRegexTrigger("身上帶著 (\\d+) 枚金幣", function()
        if eiraRunning and eiraPhase == 10 then
            local gold = matches[2]
            if tonumber(gold) > 0 then
                cecho("\n<green>[Eira] 存入 " .. gold .. " 枚金幣\n")
                eiraDelayCmd(2, "deposit " .. gold)
                local tid = tempTimer(4, function()
                    if eiraRunning then
                        eiraPhase = 11
                        cecho("\n<green>[Eira] 存錢完成！等待魔法盾消失...\n")
                        if eiraShieldGone then
                            eiraReturnToBase()
                        end
                    end
                end)
                table.insert(eiraTimers, tid)
            else
                eiraPhase = 11
                cecho("\n<green>[Eira] 身上沒錢，等待魔法盾消失...\n")
                if eiraShieldGone then
                    eiraReturnToBase()
                end
            end
        end
    end)
    table.insert(eiraTriggers, t10b)

    local t11 = tempTrigger("魔法盾消失了", function()
        if eiraRunning then
            eiraShieldGone = true
            if eiraPhase == 0 or eiraPhase == 11 then
                eiraReturnToBase()
            elseif eiraPhase == 10 then
                cecho("\n<yellow>[Eira] 魔法盾消失！等賣完東西再回訓練廳\n")
            else
                cecho("\n<yellow>[Eira] 魔法盾消失！等打完怪再回訓練廳\n")
            end
        end
    end)
    table.insert(eiraTriggers, t11)

    local t12 = tempTrigger("這裡沒有這個人", function()
        if eiraRunning and eiraPhase >= 2 and eiraPhase <= 9 then
            local tid = tempTimer(15, function()
                if eiraRunning then
                    if eiraPhase == 2 then send("kill quiver")
                    elseif eiraPhase == 3 then send("kill miller")
                    elseif eiraPhase == 4 then send("kill pigeon")
                    elseif eiraPhase == 5 then send("kill idyllic")
                    elseif eiraPhase == 6 then send("kill colchicum")
                    elseif eiraPhase == 7 then send("kill giselle")
                    elseif eiraPhase == 8 then send("kill shinny")
                    elseif eiraPhase == 9 then send("kill stoney")
                    end
                end
            end)
            table.insert(eiraTimers, tid)
        end
    end)
    table.insert(eiraTriggers, t12)

    local t13 = tempTrigger("還沒有恢復", function()
        if eiraRunning then
            local tid = tempTimer(3, function()
                if eiraRunning then
                    if eiraPhase == 2 then send("kill quiver")
                    elseif eiraPhase == 3 then send("kill miller")
                    elseif eiraPhase == 4 then send("kill pigeon")
                    elseif eiraPhase == 5 then send("kill idyllic")
                    elseif eiraPhase == 6 then send("kill colchicum")
                    elseif eiraPhase == 7 then send("kill giselle")
                    elseif eiraPhase == 8 then send("kill shinny")
                    elseif eiraPhase == 9 then send("kill stoney")
                    end
                end
            end)
            table.insert(eiraTimers, tid)
        end
    end)
    table.insert(eiraTriggers, t13)

    disableTimer("look")

    cecho("\n<green>[Eira] 自動腳本 v27 已啟動！\n")
    cecho("<green>[Eira] 使用 ONE castall (訓練廳)\n")
    cecho("<green>[Eira] 發呆中的玩家不算排隊\n")
    cecho("<green>[Eira] 流程: castall -> Quiver -> Miller -> Pigeon -> Idyllic -> Colchicum -> Giselle -> Shinny -> Stoney -> 賣東西存錢 -> 回訓練廳\n")
end

function stopEiraBot()
    eiraRunning = false
    if eiraTimers then
        for _, id in ipairs(eiraTimers) do
            pcall(function() killTimer(id) end)
        end
    end
    eiraTimers = {}
    if eiraTriggers then
        for _, id in ipairs(eiraTriggers) do
            pcall(function() killTrigger(id) end)
        end
    end
    eiraTriggers = {}
    disableTimer("look")
    cecho("\n<red>[Eira] 自動腳本已停止\n")
end
