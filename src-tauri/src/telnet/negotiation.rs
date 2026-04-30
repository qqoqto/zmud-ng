//! Telnet IAC 序列處理。
//!
//! IAC = 0xFF。Telnet 協議所有控制訊息都以 IAC 開頭。
//! 此模組負責:
//! 1. 從原始 byte stream 中剝離 IAC 序列,只留下要顯示的純文字 bytes
//! 2. 解析 IAC 序列、決定該回應什麼(NAWS、TTYPE 等)
//! 3. 偵測 GA / EOR(視為提示符邊界)
//! 4. 偵測 ECHO 切換(密碼欄位偵測)
//!
//! 策略:
//! - WILL ECHO → DO ECHO(同意伺服器幫忙 echo,我們不顯示輸入 → 密碼模式)
//! - WONT ECHO → DONT ECHO(伺服器不再 echo,我們恢復顯示 → 一般模式)
//! - NAWS:Phase 1 W2 主動 WILL NAWS,並在視窗大小變化時送子協商
//! - 其他 WILL/WONT/DO/DONT 一律以 DONT/WONT 拒絕
//! - 子協商(SB...SE)整段吞掉(不解析內容)

const IAC: u8 = 0xFF;
const DONT: u8 = 0xFE;
const DO: u8 = 0xFD;
const WONT: u8 = 0xFC;
const WILL: u8 = 0xFB;
const SB: u8 = 0xFA;
const GA: u8 = 0xF9;
const EOR: u8 = 0xEF;
const SE: u8 = 0xF0;
const NOP: u8 = 0xF1;

// Telnet option codes
const OPT_ECHO: u8 = 0x01;
#[allow(dead_code)]
const OPT_SUPPRESS_GA: u8 = 0x03;
#[allow(dead_code)]
const OPT_TERMINAL_TYPE: u8 = 0x18;
#[allow(dead_code)]
const OPT_NAWS: u8 = 0x1F;
#[allow(dead_code)]
const OPT_CHARSET: u8 = 0x2A;

/// 從 byte stream 處理 IAC 序列的狀態機。
///
/// 用法:每次收到一段 raw bytes 就丟進 `feed`,它會:
/// - 把不是 IAC 的 bytes 累積到 `clean_output`
/// - 把要回應給伺服器的 bytes 累積到 `responses`
#[derive(Debug, Default)]
pub struct IacProcessor {
    state: IacState,
    sb_buffer: Vec<u8>,
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
enum IacState {
    #[default]
    Normal,
    AfterIac,
    AfterCommand(u8), // u8 = WILL/WONT/DO/DONT
    InSubnegotiation,
    InSubnegotiationAfterIac,
}

#[derive(Debug, Default)]
pub struct IacResult {
    /// 已剝離 IAC 的純文字 bytes
    pub clean: Vec<u8>,
    /// 要送回給伺服器的回應 bytes
    pub responses: Vec<u8>,
    /// 偵測到 GA(prompt 邊界)
    pub got_ga: bool,
    /// 偵測到 EOR(prompt 邊界)
    pub got_eor: bool,
    /// 伺服器宣告 WILL ECHO(進入密碼模式 — 由伺服器幫忙 echo,客戶端不顯示)
    pub got_will_echo: bool,
    /// 伺服器宣告 WONT ECHO(離開密碼模式)
    pub got_wont_echo: bool,
}

impl IacProcessor {
    pub fn new() -> Self {
        Self::default()
    }

    /// 處理一段 raw bytes,回傳剝離結果。
    pub fn feed(&mut self, input: &[u8]) -> IacResult {
        let mut result = IacResult::default();

        for &b in input {
            match self.state {
                IacState::Normal => {
                    if b == IAC {
                        self.state = IacState::AfterIac;
                    } else {
                        result.clean.push(b);
                    }
                }
                IacState::AfterIac => {
                    match b {
                        IAC => {
                            // IAC IAC = 字面 0xFF
                            result.clean.push(IAC);
                            self.state = IacState::Normal;
                        }
                        WILL | WONT | DO | DONT => {
                            self.state = IacState::AfterCommand(b);
                        }
                        SB => {
                            self.sb_buffer.clear();
                            self.state = IacState::InSubnegotiation;
                        }
                        GA => {
                            result.got_ga = true;
                            self.state = IacState::Normal;
                        }
                        EOR => {
                            result.got_eor = true;
                            self.state = IacState::Normal;
                        }
                        NOP => {
                            self.state = IacState::Normal;
                        }
                        _ => {
                            // 未知命令,忽略
                            self.state = IacState::Normal;
                        }
                    }
                }
                IacState::AfterCommand(cmd) => {
                    // 收到 WILL/WONT/DO/DONT 後的選項位元組
                    self.handle_negotiation(cmd, b, &mut result);
                    self.state = IacState::Normal;
                }
                IacState::InSubnegotiation => {
                    if b == IAC {
                        self.state = IacState::InSubnegotiationAfterIac;
                    } else {
                        self.sb_buffer.push(b);
                    }
                }
                IacState::InSubnegotiationAfterIac => {
                    if b == SE {
                        // 子協商結束。Phase 1 W1 暫不處理內容,直接吞掉。
                        // Phase 1 W2 會解析 NAWS、TTYPE 等內容。
                        self.sb_buffer.clear();
                        self.state = IacState::Normal;
                    } else if b == IAC {
                        // 字面 IAC
                        self.sb_buffer.push(IAC);
                        self.state = IacState::InSubnegotiation;
                    } else {
                        // 異常,但容忍
                        self.sb_buffer.clear();
                        self.state = IacState::Normal;
                    }
                }
            }
        }

        result
    }

    /// 處理 WILL/WONT/DO/DONT + option,決定回應與旗標。
    fn handle_negotiation(&self, cmd: u8, opt: u8, result: &mut IacResult) {
        match (cmd, opt) {
            // === ECHO(密碼模式偵測)===
            (WILL, OPT_ECHO) => {
                // 伺服器要 echo → 我們同意,並切到密碼模式
                result.responses.extend_from_slice(&[IAC, DO, OPT_ECHO]);
                result.got_will_echo = true;
            }
            (WONT, OPT_ECHO) => {
                // 伺服器不再 echo → 我們同意,離開密碼模式
                result.responses.extend_from_slice(&[IAC, DONT, OPT_ECHO]);
                result.got_wont_echo = true;
            }

            // === 其他選項一律拒絕 ===
            (WILL, opt) => {
                // 對方要做什麼 → DONT(我們不協商選項)
                result.responses.extend_from_slice(&[IAC, DONT, opt]);
            }
            (DO, opt) => {
                // 對方要我們做什麼 → WONT
                result.responses.extend_from_slice(&[IAC, WONT, opt]);
            }
            // WONT / DONT 是被動聲明,不需回應
            (WONT, _) | (DONT, _) => {}
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passes_through_plain_text() {
        let mut p = IacProcessor::new();
        let r = p.feed(b"Hello, world!");
        assert_eq!(r.clean, b"Hello, world!");
        assert!(r.responses.is_empty());
    }

    #[test]
    fn strips_simple_iac_command() {
        let mut p = IacProcessor::new();
        // IAC GA "Hi"
        let r = p.feed(&[IAC, GA, b'H', b'i']);
        assert_eq!(r.clean, b"Hi");
        assert!(r.got_ga);
    }

    #[test]
    fn responds_to_will_unknown_with_dont() {
        let mut p = IacProcessor::new();
        // IAC WILL TTYPE(0x18) — 我們不接受 TTYPE
        let r = p.feed(&[IAC, WILL, 0x18]);
        assert_eq!(r.clean, b"");
        assert_eq!(r.responses, vec![IAC, DONT, 0x18]);
    }

    #[test]
    fn responds_to_do_unknown_with_wont() {
        let mut p = IacProcessor::new();
        let r = p.feed(&[IAC, DO, 0x18]);
        assert_eq!(r.responses, vec![IAC, WONT, 0x18]);
    }

    #[test]
    fn handles_double_iac_as_literal_ff() {
        let mut p = IacProcessor::new();
        let r = p.feed(&[IAC, IAC, b'X']);
        assert_eq!(r.clean, vec![0xFF, b'X']);
    }

    #[test]
    fn handles_subnegotiation() {
        let mut p = IacProcessor::new();
        // IAC SB <stuff> IAC SE  Hi
        let r = p.feed(&[IAC, SB, 0x01, 0x02, 0x03, IAC, SE, b'H', b'i']);
        assert_eq!(r.clean, b"Hi");
    }

    #[test]
    fn handles_split_iac_across_calls() {
        let mut p = IacProcessor::new();
        let r1 = p.feed(&[b'A', IAC]);
        let r2 = p.feed(&[GA, b'B']);
        assert_eq!(r1.clean, b"A");
        assert!(!r1.got_ga);
        assert_eq!(r2.clean, b"B");
        assert!(r2.got_ga);
    }

    // === ECHO 密碼模式偵測測試 ===

    #[test]
    fn detects_will_echo_for_password_mode() {
        let mut p = IacProcessor::new();
        // IAC WILL ECHO
        let r = p.feed(&[IAC, WILL, OPT_ECHO]);
        assert!(r.got_will_echo, "should signal entering password mode");
        assert!(!r.got_wont_echo);
        // 我們應該回 IAC DO ECHO 同意
        assert_eq!(r.responses, vec![IAC, DO, OPT_ECHO]);
    }

    #[test]
    fn detects_wont_echo_for_leaving_password_mode() {
        let mut p = IacProcessor::new();
        // IAC WONT ECHO
        let r = p.feed(&[IAC, WONT, OPT_ECHO]);
        assert!(r.got_wont_echo, "should signal leaving password mode");
        assert!(!r.got_will_echo);
        // 我們應該回 IAC DONT ECHO 同意
        assert_eq!(r.responses, vec![IAC, DONT, OPT_ECHO]);
    }

    #[test]
    fn echo_signals_with_text_around() {
        let mut p = IacProcessor::new();
        // "Pwd: " IAC WILL ECHO
        let r = p.feed(b"Pwd: \xFF\xFB\x01");
        assert_eq!(r.clean, b"Pwd: ");
        assert!(r.got_will_echo);
    }
}
