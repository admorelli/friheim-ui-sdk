//! Friheim UI SDK: the intent boundary between client plugins and the host.
//!
//! A plugin never gets a socket, credentials or raw game state. It emits an
//! [`Intent`]; the client host translates it into the wire form the
//! authoritative server re-validates (items, payment, escrow, limits, fees).
//!
//! Auction House window protocol: the host sends the intent line on the
//! private CZ 0x0F01 packet (tab-separated UTF-8, max 512 bytes) and the
//! server answers with ZC 0x0F02 BEGIN/ROW/END data lines. Nothing goes
//! through chat. A listing/order is priced in ONE currency
//! ([`AuctionCurrency`]: zeny, an episode coin/token or other valuable as
//! an item currency, any stackable item as `barter_<item id>`, earned
//! credits from gameplay only, or separate cosmetic credits for costume
//! items only). Currencies never convert into each other; the full
//! contract is `docs/auction-house-currencies.md` in friheim-market-ui,
//! mirroring the server script (`npc/custom/friheim/auction_house.txt`,
//! `OnAhWindow`) and its `friheim_ah_currency` catalogue.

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

/// Kind of an Auction House currency, exactly as the server catalogue
/// (`friheim_ah_currency.kind`) names it. Earned credits (gameplay only,
/// never bought) and cosmetic credits (costume items only) are kept apart
/// from each other and from zeny by design — no pay-to-win, no conversion
/// between any currencies. `Barter` is the client-side pseudo-kind for
/// the dynamic `barter_<item id>` codes, which have no catalogue row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurrencyKind {
    Zeny,
    Item,
    EarnedCredit,
    CosmeticCredit,
    Barter,
}

impl CurrencyKind {
    pub fn as_str(self) -> &'static str {
        match self {
            CurrencyKind::Zeny => "zeny",
            CurrencyKind::Item => "item",
            CurrencyKind::EarnedCredit => "earned_credit",
            CurrencyKind::CosmeticCredit => "cosmetic_credit",
            CurrencyKind::Barter => "barter",
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "zeny" => Some(CurrencyKind::Zeny),
            "item" => Some(CurrencyKind::Item),
            "earned_credit" => Some(CurrencyKind::EarnedCredit),
            "cosmetic_credit" => Some(CurrencyKind::CosmeticCredit),
            "barter" => Some(CurrencyKind::Barter),
            _ => None,
        }
    }
}

/// One Auction House currency as the host presents it to a plugin: a
/// snapshot, not a promise. It mirrors one server `currencies` answer
/// (`ROW currency <code> <item_id> <label> <enabled> <tax_percent>
/// <kind> <max_price>` plus its `ROW balance …` line). `enabled` is the
/// server's word; a plugin must not price in a currency that is not
/// enabled, and must never convert amounts between currencies. The
/// catalogue is extensible server-side: a new row is a new currency.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuctionCurrency {
    /// Catalogue code (`zeny`, `mora_coin`, `earned_credit`, …) or a
    /// dynamic `barter_<item id>` code. At most 32 characters.
    pub code: String,
    pub label: String,
    pub kind: CurrencyKind,
    /// Backing item for item currencies (episode coins, Blacksmith
    /// Blessing, the barter item); 0 for zeny and the credit balances.
    pub item_id: u32,
    /// Server-sent balance; `None` = unknown, never a guessed zero.
    pub balance: Option<u64>,
    pub enabled: bool,
    /// Sale tax in this currency, in percent (seller-paid sink).
    pub tax_percent: u32,
    /// Highest price per unit the server accepts in this currency.
    pub max_price: u64,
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
        // The catalogue/balance snapshot the currency picker reads.
        let currencies = Intent::AuctionHouse {
            line: "currencies".into(),
        };
        assert_eq!(currencies.wire_line(), "currencies");
        // Create tail: one optional trailing currency_code, nothing else.
        // Priced in Blacksmith Blessings, then in a barter item.
        let list = Intent::AuctionHouse {
            line: "list\t5\t1\t4\tblacksmith_blessing".into(),
        };
        assert_eq!(list.wire_line(), "list\t5\t1\t4\tblacksmith_blessing");
        let order = Intent::AuctionHouse {
            line: "order_create\t4001\t1\t2\tbarter_12103".into(),
        };
        assert_eq!(order.wire_line(), "order_create\t4001\t1\t2\tbarter_12103");
        // Zeny keeps the bare v1 line (absent code defaults to zeny).
        let zeny = Intent::AuctionHouse {
            line: "list\t5\t10\t250".into(),
        };
        assert_eq!(zeny.wire_line(), "list\t5\t10\t250");
    }

    #[test]
    fn currency_kinds_round_trip() {
        for kind in [
            CurrencyKind::Zeny,
            CurrencyKind::Item,
            CurrencyKind::EarnedCredit,
            CurrencyKind::CosmeticCredit,
            CurrencyKind::Barter,
        ] {
            assert_eq!(CurrencyKind::parse(kind.as_str()), Some(kind));
        }
        assert_eq!(
            CurrencyKind::parse("paid_power"),
            None,
            "no pay-to-win kind exists"
        );
    }
}
