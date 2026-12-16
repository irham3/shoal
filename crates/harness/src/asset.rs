//! Tokens the harness puts into pools: zoo tokens and real Stellar Asset
//! Contract (SAC) tokens, behind one small interface.

use shoal_zoo::{Class, ZooToken, ZooTokenClient};
use soroban_sdk::{
    testutils::{Address as _, IssuerFlags},
    token::{StellarAssetClient, TokenClient},
    Address, Env, String,
};

/// The token behavior under test in one matrix row.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Subject {
    /// A zoo token of this class.
    Zoo(Class),
    /// A real SAC whose issuer revokes authorization from an address.
    SacRevoke,
    /// A real SAC whose issuer claws back tokens from a holder.
    SacClawback,
}

impl Subject {
    /// Every subject the matrix runs, zoo classes first.
    pub fn all() -> [Subject; 11] {
        let mut all = [Subject::SacRevoke; 11];
        for (slot, class) in all.iter_mut().zip(Class::ADVERSARIAL) {
            *slot = Subject::Zoo(class);
        }
        all[10] = Subject::SacClawback;
        all
    }

    pub fn name(self) -> &'static str {
        match self {
            Subject::Zoo(class) => class.name(),
            Subject::SacRevoke => "sac_revoke",
            Subject::SacClawback => "sac_clawback",
        }
    }

    pub fn from_name(name: &str) -> Option<Subject> {
        match name {
            "sac_revoke" => Some(Subject::SacRevoke),
            "sac_clawback" => Some(Subject::SacClawback),
            _ => Class::from_name(name).map(Subject::Zoo),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Kind {
    Sac,
    Zoo(Class),
    /// A token the harness neither issued nor controls.
    External,
}

/// A token in a test environment, with its issuer.
#[derive(Clone)]
pub struct Asset {
    pub address: Address,
    pub admin: Address,
    kind: Kind,
}

impl Asset {
    /// A well-behaved SAC token: the other side of every pool.
    pub fn plain_sac(env: &Env) -> Asset {
        Self::sac(env, false)
    }

    /// Any SEP-41 token the harness does not control. It cannot be minted
    /// through `Asset` and has no issuer powers.
    pub fn wrap(address: Address) -> Asset {
        Asset {
            admin: address.clone(),
            address,
            kind: Kind::External,
        }
    }

    /// The token a subject is about.
    pub fn for_subject(env: &Env, subject: Subject) -> Asset {
        match subject {
            Subject::Zoo(class) => Self::zoo(env, class),
            Subject::SacRevoke | Subject::SacClawback => Self::sac(env, true),
        }
    }

    pub fn zoo(env: &Env, class: Class) -> Asset {
        let admin = Address::generate(env);
        let address = env.register(
            ZooToken,
            (
                admin.clone(),
                class,
                class.default_param(),
                String::from_str(env, class.name()),
                String::from_str(env, "ZOO"),
            ),
        );
        Asset {
            address,
            admin,
            kind: Kind::Zoo(class),
        }
    }

    fn sac(env: &Env, issuer_powers: bool) -> Asset {
        let admin = Address::generate(env);
        let sac = env.register_stellar_asset_contract_v2(admin.clone());
        if issuer_powers {
            sac.issuer().set_flag(IssuerFlags::RevocableFlag);
            sac.issuer().set_flag(IssuerFlags::ClawbackEnabledFlag);
        }
        Asset {
            address: sac.address(),
            admin,
            kind: Kind::Sac,
        }
    }

    /// One whole token in base units.
    pub fn unit(&self, env: &Env) -> i128 {
        10i128.pow(self.client(env).decimals())
    }

    pub fn client<'a>(&self, env: &Env) -> TokenClient<'a> {
        TokenClient::new(env, &self.address)
    }

    pub fn mint(&self, env: &Env, to: &Address, amount: i128) {
        match self.kind {
            Kind::Sac => StellarAssetClient::new(env, &self.address).mint(to, &amount),
            Kind::Zoo(_) => ZooTokenClient::new(env, &self.address).mint(to, &amount),
            Kind::External => panic!("the harness cannot mint an external token"),
        }
    }

    /// What `who` can actually move. For a lying token this differs from
    /// `balance`; invariants use this value.
    pub fn held(&self, env: &Env, who: &Address) -> i128 {
        match self.kind {
            Kind::Zoo(_) => ZooTokenClient::new(env, &self.address).spendable(who),
            Kind::Sac | Kind::External => self.client(env).balance(who),
        }
    }

    pub fn transfer(&self, env: &Env, from: &Address, to: &Address, amount: i128) -> bool {
        self.client(env).try_transfer(from, to, &amount).is_ok()
    }

    /// Issuer raises `who`'s balance without a transfer. Only `rebase_up`.
    pub fn can_grow(&self) -> bool {
        self.kind == Kind::Zoo(Class::RebaseUp)
    }

    pub fn grow(&self, env: &Env, who: &Address, amount: i128) {
        ZooTokenClient::new(env, &self.address).rebase(who, &amount);
    }

    /// Issuer lowers `who`'s balance: rebase down, seize or clawback.
    pub fn can_shrink(&self, subject: Subject) -> bool {
        matches!(
            subject,
            Subject::Zoo(Class::RebaseDown | Class::Seizable) | Subject::SacClawback
        )
    }

    pub fn shrink(&self, env: &Env, who: &Address, amount: i128) {
        match self.kind {
            Kind::Zoo(Class::RebaseDown) => {
                ZooTokenClient::new(env, &self.address).rebase(who, &-amount)
            }
            Kind::Zoo(_) => ZooTokenClient::new(env, &self.address).seize(who, &amount),
            Kind::Sac | Kind::External => {
                StellarAssetClient::new(env, &self.address).clawback(who, &amount)
            }
        }
    }

    /// Issuer blocks `who` from sending or receiving: freeze or revoke.
    pub fn can_block(&self, subject: Subject) -> bool {
        matches!(subject, Subject::Zoo(Class::Freezable) | Subject::SacRevoke)
    }

    pub fn block(&self, env: &Env, who: &Address, blocked: bool) {
        match self.kind {
            Kind::Sac | Kind::External => {
                StellarAssetClient::new(env, &self.address).set_authorized(who, &!blocked)
            }
            Kind::Zoo(_) => ZooTokenClient::new(env, &self.address).freeze(who, &blocked),
        }
    }
}
