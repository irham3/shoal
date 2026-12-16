extern crate std;

use soroban_sdk::{testutils::Address as _, Address, Env, String};

use crate::{Class, ZooError, ZooToken, ZooTokenClient};

struct Zoo<'a> {
    env: Env,
    token: ZooTokenClient<'a>,
    admin: Address,
    alice: Address,
    bob: Address,
}

fn zoo<'a>(class: Class) -> Zoo<'a> {
    let env = Env::default();
    env.mock_all_auths();
    let admin = Address::generate(&env);
    let id = env.register(
        ZooToken,
        (
            admin.clone(),
            class,
            class.default_param(),
            String::from_str(&env, class.name()),
            String::from_str(&env, "ZOO"),
        ),
    );
    let token = ZooTokenClient::new(&env, &id);
    let alice = Address::generate(&env);
    let bob = Address::generate(&env);
    token.mint(&alice, &1_000_000);
    Zoo {
        env,
        token,
        admin,
        alice,
        bob,
    }
}

#[test]
fn plain_moves_exact_amounts() {
    let z = zoo(Class::Plain);
    z.token.transfer(&z.alice, &z.bob, &400_000);
    assert_eq!(z.token.balance(&z.alice), 600_000);
    assert_eq!(z.token.balance(&z.bob), 400_000);
    let err = z
        .token
        .try_transfer(&z.alice, &z.bob, &600_001)
        .unwrap_err();
    assert_eq!(err, Ok(ZooError::InsufficientBalance.into()));
}

#[test]
fn fee_on_transfer_burns_param_bps() {
    let z = zoo(Class::FeeOnTransfer);
    z.token.transfer(&z.alice, &z.bob, &100_000);
    assert_eq!(z.token.balance(&z.alice), 900_000);
    assert_eq!(z.token.balance(&z.bob), 99_000);
}

#[test]
fn fee_on_transfer_also_applies_to_transfer_from() {
    let z = zoo(Class::FeeOnTransfer);
    let spender = Address::generate(&z.env);
    z.token.approve(&z.alice, &spender, &100_000, &1_000);
    z.token.transfer_from(&spender, &z.alice, &z.bob, &100_000);
    assert_eq!(z.token.balance(&z.bob), 99_000);
    assert_eq!(z.token.allowance(&z.alice, &spender), 0);
}

#[test]
fn rebase_up_raises_a_balance_without_transfer() {
    let z = zoo(Class::RebaseUp);
    z.token.rebase(&z.bob, &5_000);
    assert_eq!(z.token.balance(&z.bob), 5_000);
    assert!(z.token.try_rebase(&z.bob, &-1).is_err());
}

#[test]
fn rebase_down_lowers_a_balance_and_floors_at_zero() {
    let z = zoo(Class::RebaseDown);
    z.token.rebase(&z.alice, &-50_000);
    assert_eq!(z.token.balance(&z.alice), 950_000);
    z.token.rebase(&z.alice, &-2_000_000);
    assert_eq!(z.token.balance(&z.alice), 0);
    assert!(z.token.try_rebase(&z.alice, &1).is_err());
}

#[test]
fn balance_liar_reports_more_than_it_can_move() {
    let z = zoo(Class::BalanceLiar);
    assert_eq!(z.token.balance(&z.alice), 1_010_000);
    assert_eq!(z.token.spendable(&z.alice), 1_000_000);
    assert!(z.token.try_transfer(&z.alice, &z.bob, &1_010_000).is_err());
}

#[test]
fn freezable_blocks_both_directions_until_unfrozen() {
    let z = zoo(Class::Freezable);
    z.token.freeze(&z.bob, &true);
    let err = z.token.try_transfer(&z.alice, &z.bob, &1).unwrap_err();
    assert_eq!(err, Ok(ZooError::Frozen.into()));
    z.token.freeze(&z.bob, &false);
    z.token.transfer(&z.alice, &z.bob, &1);
    z.token.freeze(&z.bob, &true);
    assert!(z.token.try_transfer(&z.bob, &z.alice, &1).is_err());
}

#[test]
fn seizable_moves_tokens_to_admin() {
    let z = zoo(Class::Seizable);
    z.token.seize(&z.alice, &250_000);
    assert_eq!(z.token.balance(&z.alice), 750_000);
    assert_eq!(z.token.balance(&z.admin), 250_000);
}

#[test]
fn admin_powers_are_limited_to_their_class() {
    let z = zoo(Class::Plain);
    assert!(z.token.try_seize(&z.alice, &1).is_err());
    assert!(z.token.try_freeze(&z.alice, &true).is_err());
    assert!(z.token.try_rebase(&z.alice, &1).is_err());
}

#[test]
fn decimals_classes_report_extremes() {
    assert_eq!(zoo(Class::Decimals0).token.decimals(), 0);
    assert_eq!(zoo(Class::Decimals18).token.decimals(), 18);
    assert_eq!(zoo(Class::Plain).token.decimals(), 7);
}

#[test]
fn transfer_returns_quietly_moves_only_what_exists() {
    let z = zoo(Class::TransferReturnsQuietly);
    z.token.transfer(&z.alice, &z.bob, &5_000_000);
    assert_eq!(z.token.balance(&z.alice), 0);
    assert_eq!(z.token.balance(&z.bob), 1_000_000);
    z.token.transfer(&z.bob, &z.alice, &-500);
    assert_eq!(z.token.balance(&z.bob), 1_000_000);
}

#[test]
fn class_names_round_trip() {
    for class in Class::ADVERSARIAL {
        assert_eq!(Class::from_name(class.name()), Some(class));
    }
    assert_eq!(Class::from_name("plain"), Some(Class::Plain));
    assert_eq!(Class::from_name("nope"), None);
}
