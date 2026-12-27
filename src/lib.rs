//! Friheim UI SDK: the intent boundary between client plugins and the host.
//!
//! A plugin never gets a socket, credentials or raw game state. It emits an
//! [`Intent`]; the client host translates it into the wire form the
//! authoritative server re-validates (items, zeny, escrow, limits, fees).
//!
//! Auction House window protocol v1: the host sends the intent line on the
//! private CZ 0x0F01 packet (tab-separated UTF-8, max 512 bytes) and the
//! server answers with ZC 0x0F02 BEGIN/ROW/END data lines. Nothing goes
//! through chat.

/// One plugin intent. Versioned with the host protocol.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Intent {
    /// Open a server-driven window by name (e.g. "auction-house").
    OpenWindow {
        window: &'static str,
        argument: String,
    },
    /// One Auction House window intent line, already tab-separated
    /// (see friheim-market-ui `Action::intent_line`).
    AuctionHouse { line: String },
}

impl Intent {
    /// The wire line the host sends for this intent. For the Auction
    /// House this is the CZ 0x0F01 payload; the server script
    /// (`npc/custom/friheim/auction_house.txt`, OnAhWindow) re-validates
    /// everything before acting.
    pub fn wire_line(&self) -> String {
        match self {
            Intent::AuctionHouse { line } => line.clone(),
            Intent::OpenWindow { window, argument } if *window == "auction-house" => {
                if argument.is_empty() {
                    "open".to_owned()
                } else {
                    format!("browse\t{argument}")
                }
            }
            Intent::OpenWindow { window, .. } => format!("@{window}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auction_house_intent_wire_line() {
        let open = Intent::OpenWindow {
            window: "auction-house",
            argument: String::new(),
        };
        assert_eq!(open.wire_line(), "open");
        let search = Intent::OpenWindow {
            window: "auction-house",
            argument: "Poring".into(),
        };
        assert_eq!(search.wire_line(), "browse\tPoring");
        let buy = Intent::AuctionHouse {
            line: "buy\t7\t3".into(),
        };
        assert_eq!(buy.wire_line(), "buy\t7\t3");
    }
}
