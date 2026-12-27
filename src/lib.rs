//! Friheim UI SDK: the intent boundary between client plugins and the host.
//!
//! A plugin never gets a socket, credentials or raw game state. It emits an
//! [`Intent`]; the client host translates it into the wire form the
//! authoritative server re-validates (items, payment, escrow, limits, fees).
//!
//! Auction House window protocol v1/v2: the host sends the intent line on
//! the private CZ 0x0F01 packet (tab-separated UTF-8, max 512 bytes) and
//! the server answers with ZC 0x0F02 BEGIN/UNIT/ROW/END data lines.
//! Nothing goes through chat. V2 prices a listing/order/claim in one
//! payment unit ([`PaymentUnit`]: zeny, episode coins/tokens, valuables
//! such as Blessings, a named barter item, credits earned through
//! gameplay, or separate cosmetic credits). Units never convert into
//! each other; the full contract is `docs/auction-house-units.md` in
//! friheim-market-ui.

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

/// Category of an Auction House payment unit. Earned credits (gameplay
/// only, never bought) and cosmetic credits (cosmetics only) are kept
/// apart from each other and from zeny by design — no pay-to-win, no
/// conversion between any units.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnitCategory {
    Currency,
    Episode,
    Valuable,
    Barter,
    Earned,
    Cosmetic,
}

impl UnitCategory {
    pub fn as_str(self) -> &'static str {
        match self {
            UnitCategory::Currency => "currency",
            UnitCategory::Episode => "episode",
            UnitCategory::Valuable => "valuable",
            UnitCategory::Barter => "barter",
            UnitCategory::Earned => "earned",
            UnitCategory::Cosmetic => "cosmetic",
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "currency" => Some(UnitCategory::Currency),
            "episode" => Some(UnitCategory::Episode),
            "valuable" => Some(UnitCategory::Valuable),
            "barter" => Some(UnitCategory::Barter),
            "earned" => Some(UnitCategory::Earned),
            "cosmetic" => Some(UnitCategory::Cosmetic),
            _ => None,
        }
    }
}

/// One payment unit as the host presents it to a plugin: a snapshot, not
/// a promise. `enabled` is the server's word (its `UNIT` line); a plugin
/// must not price in a unit that is not enabled, and must never convert
/// amounts between units. The catalogue is extensible server-side.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaymentUnit {
    pub id: String,
    pub label: String,
    pub category: UnitCategory,
    /// Backing item for item-backed units (episode coins, Blessings…);
    /// 0 for zeny/credits and generic barter.
    pub item_id: u32,
    /// Server-sent balance; `None` = unknown, never a guessed zero.
    pub balance: Option<u64>,
    pub enabled: bool,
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
        // V2 create tail: priced in Blessings, not zeny.
        let list = Intent::AuctionHouse {
            line: "list\t5\t1\t4\tblessings\t6635".into(),
        };
        assert_eq!(list.wire_line(), "list\t5\t1\t4\tblessings\t6635");
    }

    #[test]
    fn unit_categories_round_trip() {
        for category in [
            UnitCategory::Currency,
            UnitCategory::Episode,
            UnitCategory::Valuable,
            UnitCategory::Barter,
            UnitCategory::Earned,
            UnitCategory::Cosmetic,
        ] {
            assert_eq!(UnitCategory::parse(category.as_str()), Some(category));
        }
        assert_eq!(
            UnitCategory::parse("paid_power"),
            None,
            "no pay-to-win category exists"
        );
    }
}
