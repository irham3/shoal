//! Aquarius constant-product pool: its interface, a stub for the plane it
//! reports to, and the adapter.

use soroban_sdk::{
    contract, contractclient, contractimpl, token::TokenClient, Address, BytesN, Env, Symbol,
    Vec as HostVec,
};

use crate::{
    adapter::{
        call_error, exports, two_of, Accounting, AdapterKind, CallError, ExactOut, PoolAdapter,
    },
    asset::Asset,
};

/// The pool deploys its own LP token from an uploaded wasm. This is the one
/// Aquarius ships next to the pool.
const LP_TOKEN_WASM: &[u8] = include_bytes!("../../../targets/aquarius-lp-token-03a865a.wasm");
/// A 0.3% swap fee, in basis points.
const FEE_BPS: u32 = 30;

/// Emergency, rewards, operations and pause admins, then the emergency pause
/// admins.
type PrivilegedAddresses = (Address, Address, Address, Address, HostVec<Address>);

/// Only the functions the harness calls are declared. `initialize` takes the
/// arguments of version 1.5.0; later versions changed them.
#[contractclient(name = "AquariusClient")]
pub trait Aquarius {
    fn init_pools_plane(env: Env, plane: Address);
    fn initialize(
        env: Env,
        admin: Address,
        privileged_addrs: PrivilegedAddresses,
        router: Address,
        lp_token_wasm_hash: BytesN<32>,
        tokens: HostVec<Address>,
        fee_fraction: u32,
    );
    fn share_id(env: Env) -> Address;
    fn deposit(
        env: Env,
        user: Address,
        desired_amounts: HostVec<u128>,
        min_shares: u128,
    ) -> (HostVec<u128>, u128);
    fn withdraw(
        env: Env,
        user: Address,
        share_amount: u128,
        min_amounts: HostVec<u128>,
    ) -> HostVec<u128>;
    fn swap(
        env: Env,
        user: Address,
        in_idx: u32,
        out_idx: u32,
        in_amount: u128,
        out_min: u128,
    ) -> u128;
    fn swap_strict_receive(
        env: Env,
        user: Address,
        in_idx: u32,
        out_idx: u32,
        out_amount: u128,
        in_max: u128,
    ) -> u128;
    fn get_reserves(env: Env) -> HostVec<u128>;
}

/// The pool pushes its reserves to a "plane" contract that quotes routes.
/// Nothing under test reads them back, so this one drops them.
#[contract]
pub struct SilentPlane;

#[contractimpl]
impl SilentPlane {
    pub fn update(
        _env: Env,
        _contract: Address,
        _pool_type: Symbol,
        _init_args: HostVec<u128>,
        _reserves: HostVec<u128>,
    ) {
    }
}

/// Adapter for an Aquarius constant-product pool: internal books, a 0.3% fee
/// and no permissionless resync. Rewards are left unconfigured.
pub struct AquariusPool {
    env: Env,
    pool: Address,
    tokens: [Asset; 2],
    has_exact_out: bool,
}

impl AquariusPool {
    pub fn setup(
        env: &Env,
        wasm: &[u8],
        tokens: Vec<Asset>,
        lp: &Address,
        amounts: &[i128],
    ) -> Result<Self, CallError> {
        let tokens = two_of(AdapterKind::Aquarius, tokens)?;
        let plane = env.register(SilentPlane, ());
        let lp_token_wasm_hash = env.deployer().upload_contract_wasm(LP_TOKEN_WASM);
        let adapter = AquariusPool {
            env: env.clone(),
            pool: env.register(wasm, ()),
            tokens,
            has_exact_out: exports(wasm, "swap_strict_receive"),
        };
        let admin = || lp.clone();
        let client = adapter.client();
        client
            .try_init_pools_plane(&plane)
            .map_err(call_error)?
            .map_err(call_error)?;
        client
            .try_initialize(
                lp,
                &(admin(), admin(), admin(), admin(), HostVec::new(env)),
                lp,
                &lp_token_wasm_hash,
                &HostVec::from_iter(env, adapter.tokens.iter().map(|t| t.address.clone())),
                &FEE_BPS,
            )
            .map_err(call_error)?
            .map_err(call_error)?;
        adapter.deposit(lp, amounts)?;
        Ok(adapter)
    }

    fn client(&self) -> AquariusClient<'_> {
        AquariusClient::new(&self.env, &self.pool)
    }
}

/// The pool takes unsigned amounts, so a negative one cannot be sent at all.
fn unsigned(amount: i128) -> Result<u128, CallError> {
    u128::try_from(amount).map_err(call_error)
}

fn index(token: usize) -> Result<u32, CallError> {
    u32::try_from(token).map_err(call_error)
}

impl PoolAdapter for AquariusPool {
    fn accounting(&self) -> Accounting {
        Accounting::Internal
    }

    fn address(&self) -> &Address {
        &self.pool
    }

    fn tokens(&self) -> &[Asset] {
        &self.tokens
    }

    fn swap(
        &self,
        user: &Address,
        token_in: usize,
        token_out: usize,
        amount: i128,
    ) -> Result<i128, CallError> {
        let out = self
            .client()
            .try_swap(
                user,
                &index(token_in)?,
                &index(token_out)?,
                &unsigned(amount)?,
                &0,
            )
            .map_err(call_error)?
            .map_err(call_error)?;
        i128::try_from(out).map_err(call_error)
    }

    fn exact_out(&self) -> Option<&dyn ExactOut> {
        self.has_exact_out.then_some(self as &dyn ExactOut)
    }

    fn deposit(&self, user: &Address, amounts: &[i128]) -> Result<(), CallError> {
        let [a, b] = two_of(AdapterKind::Aquarius, amounts.to_vec())?;
        let desired = HostVec::from_array(&self.env, [unsigned(a)?, unsigned(b)?]);
        self.client()
            .try_deposit(user, &desired, &0)
            .map_err(call_error)?
            .map_err(call_error)?;
        Ok(())
    }

    fn withdraw(&self, user: &Address, share_bps: i128) -> Result<(), CallError> {
        let held = TokenClient::new(&self.env, &self.client().share_id()).balance(user);
        self.client()
            .try_withdraw(
                user,
                &unsigned(held * share_bps / 10_000)?,
                &HostVec::from_array(&self.env, [0, 0]),
            )
            .map_err(call_error)?
            .map_err(call_error)?;
        Ok(())
    }

    fn books(&self) -> Vec<i128> {
        self.client()
            .get_reserves()
            .iter()
            .map(|reserve| i128::try_from(reserve).expect("reserves fit a token balance"))
            .collect()
    }

    /// This version has no `sync`. Doing nothing lets the liveness check retry
    /// and report whatever still blocks the pool.
    fn resync(&self) -> Result<(), CallError> {
        Ok(())
    }

    fn skim(&self, _to: &Address) -> Option<Result<(), CallError>> {
        None
    }
}

impl ExactOut for AquariusPool {
    fn swap_exact_out(
        &self,
        user: &Address,
        token_in: usize,
        token_out: usize,
        amount_out: i128,
        max_in: Option<i128>,
    ) -> Result<(), CallError> {
        self.client()
            .try_swap_strict_receive(
                user,
                &index(token_in)?,
                &index(token_out)?,
                &unsigned(amount_out)?,
                &max_in.map_or(Ok(u128::MAX), unsigned)?,
            )
            .map_err(call_error)?
            .map_err(call_error)?;
        Ok(())
    }
}
