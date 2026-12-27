//! Friheim UI SDK: the intent boundary between client plugins and the host.
//!
//! A plugin never gets a socket, credentials or raw game state. It emits an
//! [`Intent`]; the client host translates it into the wire form the
//! authoritative server re-validates (items, zeny, escrow, limits, fees).

/// One plugin intent. Versioned with the host protocol.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Intent {
    /// Open a server-driven window by name (e.g. "auction-house").
    OpenWindow { window: &'static str, argument: String },
}

impl Intent {
    /// The chat-line wire form the host sends for this intent today.
    /// The Auction House server script binds `@ah`; see friheim-market-ui.
    pub fn wire_line(&self) -> String {
        match self {
            Intent::OpenWindow { window, argument } if *window == "auction-house" => {
                if argument.is_empty() {
                    "@ah".to_owned()
                } else {
                    format!("@ah {argument}")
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
        let open = Intent::OpenWindow { window: "auction-house", argument: String::new() };
        assert_eq!(open.wire_line(), "@ah");
        let search = Intent::OpenWindow { window: "auction-house", argument: "search Poring".into() };
        assert_eq!(search.wire_line(), "@ah search Poring");
    }
}
