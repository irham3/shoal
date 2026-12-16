use soroban_sdk::contracttype;

/// The misbehavior a zoo token is deployed with. Fixed at construction.
///
/// The integer values are part of the public interface: the stellar CLI and
/// `deployments/testnet.json` refer to classes by number.
#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Class {
    /// Behaves like a plain SEP-41 token. The control group.
    Plain = 0,
    /// Burns `param` basis points of every transfer, so the receiver gets less
    /// than the amount named in the call.
    FeeOnTransfer = 1,
    /// The admin can raise any holder's balance with `rebase`, with no transfer.
    RebaseUp = 2,
    /// The admin can lower any holder's balance with `rebase`, with no transfer.
    RebaseDown = 3,
    /// `balance` reports `param` basis points more than the holder can move.
    BalanceLiar = 4,
    /// The admin can block transfers from or to an address, like a SAC
    /// authorization revoke.
    Freezable = 5,
    /// The admin can take tokens from any holder, like a SAC clawback.
    Seizable = 6,
    /// Reports 0 decimals.
    Decimals0 = 7,
    /// Reports 18 decimals.
    Decimals18 = 8,
    /// A transfer it cannot honor returns without an error: more than the
    /// sender holds moves what exists, and a negative amount moves nothing.
    TransferReturnsQuietly = 9,
}

impl Class {
    /// Every adversarial class, in a stable order. `Plain` is left out.
    pub const ADVERSARIAL: [Class; 9] = [
        Class::FeeOnTransfer,
        Class::RebaseUp,
        Class::RebaseDown,
        Class::BalanceLiar,
        Class::Freezable,
        Class::Seizable,
        Class::Decimals0,
        Class::Decimals18,
        Class::TransferReturnsQuietly,
    ];

    /// Snake-case name used on the command line and in reports.
    pub const fn name(self) -> &'static str {
        match self {
            Class::Plain => "plain",
            Class::FeeOnTransfer => "fee_on_transfer",
            Class::RebaseUp => "rebase_up",
            Class::RebaseDown => "rebase_down",
            Class::BalanceLiar => "balance_liar",
            Class::Freezable => "freezable",
            Class::Seizable => "seizable",
            Class::Decimals0 => "decimals_0",
            Class::Decimals18 => "decimals_18",
            Class::TransferReturnsQuietly => "transfer_returns_quietly",
        }
    }

    /// Parses a name produced by [`Class::name`].
    pub fn from_name(name: &str) -> Option<Class> {
        let mut all = [Class::Plain; 10];
        all[1..].copy_from_slice(&Class::ADVERSARIAL);
        all.into_iter().find(|c| c.name() == name)
    }

    /// Decimals the token reports.
    pub const fn decimals(self) -> u32 {
        match self {
            Class::Decimals0 => 0,
            Class::Decimals18 => 18,
            _ => 7,
        }
    }

    /// The `param` a deployment uses when none is given: 100 basis points for
    /// the two classes that read it, 0 for the rest.
    pub const fn default_param(self) -> i128 {
        match self {
            Class::FeeOnTransfer | Class::BalanceLiar => 100,
            _ => 0,
        }
    }
}
