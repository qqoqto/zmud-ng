//! Telnet IAC 序列處理。
//!
//! IAC = 0xFF。Telnet 協議所有控制訊息都以 IAC 開頭。
//! 此模組負責:
//! 1. 從原始 byte stream 中剝離 IAC 序列,只留下要顯示的純文字 bytes
//! 2. 解析 IAC 序列、決定該回應什麼(NAWS、TTYPE 等)
//! 3. 偵測 GA / EOR(視為提示符邊界)
//!
//! Phase 1 W1 採取「保守策略」:
//! - WILL/WONT/DO/DONT 全部以 DONT/WONT 拒絕(只接受顯示協議)
//! - GA / EOR 不主動處理(留給 Phase 1 W2 做 prompt 偵測)
//! - 子協商(SB...SE)整段吞掉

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
                    let response = match cmd {
                        // 對方要做什麼 → 一律 DONT(我們不協商選項)
                        WILL => Some((DONT, b)),
                        // 對方不做某事 → 不回應(WONT 是被動聲明)
                        WONT => None,
                        // 對方要我們做什麼 → 一律 WONT
                        DO => Some((WONT, b)),
                        // 對方不要我們做某事 → 不回應
                        DONT => None,
                        _ => None,
                    };
                    if let Some((reply_cmd, opt)) = response {
                        result.responses.extend_from_slice(&[IAC, reply_cmd, opt]);
                    }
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
        // IAC GA "Hello"
        let r = p.feed(&[IAC, GA, b'H', b'i']);
        assert_eq!(r.clean, b"Hi");
        assert!(r.got_ga);
    }

    #[test]
    fn responds_to_will_with_dont() {
        let mut p = IacProcessor::new();
        // IAC WILL ECHO(0x01)
        let r = p.feed(&[IAC, WILL, 0x01]);
        assert_eq!(r.clean, b"");
        assert_eq!(r.responses, vec![IAC, DONT, 0x01]);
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
}
