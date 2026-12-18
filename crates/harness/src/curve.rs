//! Curve StableSwap on Soroban: its interface, deployment through Curve's own
//! factory, and the adapter. Curve has not published the Soroban source; the
//! types below follow the contract spec embedded in the published wasm.

use soroban_sdk::{
    contractclient, contracttype, Address, BytesN, Env, MuxedAddress, String as HostString, Symbol,
    Vec as HostVec,
};

use crate::{
    adapter::{call_error, Accounting, CallError, PoolAdapter},
    asset::Asset,
};

/// Curve's factory, vendored next to the pool wasm. Pools refuse to run
/// unless a registered factory deployed them.
const FACTORY_WASM: &[u8] = include_bytes!("../../../targets/curve-factory-5e9a846.wasm");

/// Pool parameters, in the units Curve's factory takes: A = 200, a 0.04%
/// fee on a 10^10 denominator, a 2x off-peg multiplier and an 866 second
/// oracle window, the defaults of Curve's EVM StableSwap-NG factory.
const AMPLIFICATION: i128 = 200;
const FEE: i128 = 4_000_000;
const OFFPEG_FEE_MULTIPLIER: i128 = 20_000_000_000;
const MA_EXP_TIME: u64 = 866;
/// Asset type 0 is a plain token with no rate oracle.
const PLAIN_ASSET: u32 = 0;

#[contracttype]
#[derive(Clone, Debug)]
pub struct PlainPoolParams {
    pub amplification: i128,
    pub asset_types: HostVec<u32>,
    pub coins: HostVec<Address>,
    pub fee: i128,
    pub ma_exp_time: u64,
    pub methods: HostVec<Symbol>,
    pub name: HostString,
    pub offpeg_fee_multiplier: i128,
    pub oracles: HostVec<Address>,
    pub symbol: HostString,
    pub wasm_hash: BytesN<32>,
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct PlainPoolDeployment {
    pub coin_count: u32,
    pub deployed_at: u64,
    pub implementation_index: u32,
    pub pool: Address,
    pub pool_index: u32,
    pub pool_index_within_coin_count: u32,
    pub wasm_hash: BytesN<32>,
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct Reserves {
    pub admin_balances: HostVec<i128>,
    pub balances: HostVec<i128>,
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct PoolImplementation {
    pub coin_count: u32,
    pub deployable: bool,
    pub implementation_index: u32,
    pub registered_at: u64,
    pub wasm_hash: BytesN<32>,
}

/// Only the functions the harness calls are declared.
#[contractclient(name = "FactoryClient")]
pub trait Factory {
    fn register_implementation(
        env: Env,
        coin_count: u32,
        wasm_hash: BytesN<32>,
    ) -> PoolImplementation;
    fn set_implementation_deployable(
        env: Env,
        coin_count: u32,
        implementation_index: u32,
        deployable: bool,
    );
    fn deploy_plain_pool(
        env: Env,
        deployer: Address,
        params: PlainPoolParams,
    ) -> PlainPoolDeployment;
}

#[contractclient(name = "PoolClient")]
pub trait Pool {
    fn exchange(
        env: Env,
        caller: Address,
        i: u32,
        j: u32,
        dx: i128,
        min_dy: i128,
        receiver: MuxedAddress,
    ) -> i128;
    fn add_liquidity(
        env: Env,
        caller: Address,
        amounts: HostVec<i128>,
        min_mint: i128,
        receiver: MuxedAddress,
    ) -> i128;
    fn remove_liquidity(
        env: Env,
        caller: Address,
        burn_amount: i128,
        min_amounts: HostVec<i128>,
        receiver: MuxedAddress,
        claim_admin_fees: bool,
    ) -> HostVec<i128>;
    fn reserves(env: Env) -> Reserves;
    fn get_virtual_price(env: Env) -> i128;
    fn balance(env: Env, account: Address) -> i128;
}

/// Adapter for a Curve StableSwap plain pool of two or three tokens, with
/// internal books and no permissionless resync.
pub struct CurveStableSwap {
    env: Env,
    pool: Address,
    tokens: Vec<Asset>,
}

impl CurveStableSwap {
    pub fn setup(
        env: &Env,
        wasm: &[u8],
        tokens: Vec<Asset>,
        lp: &Address,
        amounts: &[i128],
    ) -> Result<Self, CallError> {
        let coin_count = u32::try_from(tokens.len()).map_err(call_error)?;
        let factory = env.register(FACTORY_WASM, (lp.clone(), MuxedAddress::from(lp.clone())));
        let factory = FactoryClient::new(env, &factory);
        let wasm_hash = env.deployer().upload_contract_wasm(wasm);
        let implementation = factory
            .try_register_implementation(&coin_count, &wasm_hash)
            .map_err(call_error)?
            .map_err(call_error)?;
        factory
            .try_set_implementation_deployable(
                &coin_count,
                &implementation.implementation_index,
                &true,
            )
            .map_err(call_error)?
            .map_err(call_error)?;
        let params = PlainPoolParams {
            amplification: AMPLIFICATION,
            asset_types: HostVec::from_iter(env, tokens.iter().map(|_| PLAIN_ASSET)),
            coins: HostVec::from_iter(env, tokens.iter().map(|t| t.address.clone())),
            fee: FEE,
            ma_exp_time: MA_EXP_TIME,
            methods: HostVec::new(env),
            name: HostString::from_str(env, "shoal"),
            offpeg_fee_multiplier: OFFPEG_FEE_MULTIPLIER,
            oracles: HostVec::new(env),
            symbol: HostString::from_str(env, "SHOAL"),
            wasm_hash,
        };
        let deployment = factory
            .try_deploy_plain_pool(lp, &params)
            .map_err(call_error)?
            .map_err(call_error)?;
        let adapter = CurveStableSwap {
            env: env.clone(),
            pool: deployment.pool,
            tokens,
        };
        adapter.deposit(lp, amounts)?;
        Ok(adapter)
    }

    fn client(&self) -> PoolClient<'_> {
        PoolClient::new(&self.env, &self.pool)
    }

    fn host_vec(&self, items: &[i128]) -> HostVec<i128> {
        HostVec::from_iter(&self.env, items.iter().copied())
    }
}

impl PoolAdapter for CurveStableSwap {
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
        let index = |i: usize| u32::try_from(i).map_err(call_error);
        self.client()
            .try_exchange(
                user,
                &index(token_in)?,
                &index(token_out)?,
                &amount,
                &0,
                user,
            )
            .map_err(call_error)?
            .map_err(call_error)
    }

    fn deposit(&self, user: &Address, amounts: &[i128]) -> Result<(), CallError> {
        self.client()
            .try_add_liquidity(user, &self.host_vec(amounts), &0, user)
            .map_err(call_error)?
            .map_err(call_error)?;
        Ok(())
    }

    fn withdraw(&self, user: &Address, share_bps: i128) -> Result<(), CallError> {
        let burn = self.client().balance(user) * share_bps / 10_000;
        self.client()
            .try_remove_liquidity(
                user,
                &burn,
                &self.host_vec(&vec![0; self.tokens.len()]),
                user,
                &false,
            )
            .map_err(call_error)?
            .map_err(call_error)?;
        Ok(())
    }

    /// LP balances plus the admin fees the pool holds until they are
    /// claimed: everything the pool has recorded as its own.
    fn books(&self) -> Vec<i128> {
        let reserves = self.client().reserves();
        reserves
            .balances
            .iter()
            .zip(reserves.admin_balances.iter())
            .map(|(lp, admin)| lp + admin)
            .collect()
    }

    /// Curve has no `sync` or `gulp`. Doing nothing lets the liveness check
    /// retry and report whatever still blocks the pool.
    fn resync(&self) -> Result<(), CallError> {
        Ok(())
    }

    fn skim(&self, _to: &Address) -> Option<Result<(), CallError>> {
        None
    }

    fn virtual_price(&self) -> Option<i128> {
        self.client().try_get_virtual_price().ok()?.ok()
    }
}
