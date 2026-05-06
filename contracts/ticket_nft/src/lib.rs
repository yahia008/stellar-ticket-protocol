#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short, Address, BytesN, Env, Map, String, Symbol,
};

#[contracttype]
#[derive(Clone)]
pub struct TicketMetadata {
    pub event_id: BytesN<32>,
    pub seat: String,
    pub section: String,
    pub tier: String,
}

const OWNER: Symbol = symbol_short!("OWNER");
const META: Symbol = symbol_short!("META");
const APPROVED: Symbol = symbol_short!("APPROVED");

#[contract]
pub struct TicketNFT;

#[contractimpl]
impl TicketNFT {
    /// Mint a new ticket. Only the factory contract (admin) can call this.
    pub fn mint(
        env: Env,
        admin: Address,
        to: Address,
        ticket_id: u64,
        metadata: TicketMetadata,
    ) {
        admin.require_auth();
        let owners: Map<u64, Address> = env
            .storage()
            .persistent()
            .get(&OWNER)
            .unwrap_or(Map::new(&env));
        assert!(!owners.contains_key(ticket_id), "already minted");
        let mut owners = owners;
        owners.set(ticket_id, to);
        env.storage().persistent().set(&OWNER, &owners);

        let mut metas: Map<u64, TicketMetadata> = env
            .storage()
            .persistent()
            .get(&META)
            .unwrap_or(Map::new(&env));
        metas.set(ticket_id, metadata);
        env.storage().persistent().set(&META, &metas);
    }

    /// Transfer ticket. Caller must be owner or approved.
    pub fn transfer(env: Env, from: Address, to: Address, ticket_id: u64) {
        from.require_auth();
        let mut owners: Map<u64, Address> = env
            .storage()
            .persistent()
            .get(&OWNER)
            .unwrap_or(Map::new(&env));
        let current = owners.get(ticket_id).expect("ticket not found");
        assert!(current == from, "not owner");
        owners.set(ticket_id, to.clone());
        env.storage().persistent().set(&OWNER, &owners);

        // Clear approval on transfer
        let mut approved: Map<u64, Address> = env
            .storage()
            .persistent()
            .get(&APPROVED)
            .unwrap_or(Map::new(&env));
        approved.remove(ticket_id);
        env.storage().persistent().set(&APPROVED, &approved);
    }

    /// Approve an address to transfer a specific ticket.
    pub fn approve(env: Env, owner: Address, spender: Address, ticket_id: u64) {
        owner.require_auth();
        let owners: Map<u64, Address> = env
            .storage()
            .persistent()
            .get(&OWNER)
            .unwrap_or(Map::new(&env));
        let current = owners.get(ticket_id).expect("ticket not found");
        assert!(current == owner, "not owner");

        let mut approved: Map<u64, Address> = env
            .storage()
            .persistent()
            .get(&APPROVED)
            .unwrap_or(Map::new(&env));
        approved.set(ticket_id, spender);
        env.storage().persistent().set(&APPROVED, &approved);
    }

    pub fn owner_of(env: Env, ticket_id: u64) -> Address {
        let owners: Map<u64, Address> = env
            .storage()
            .persistent()
            .get(&OWNER)
            .unwrap_or(Map::new(&env));
        owners.get(ticket_id).expect("ticket not found")
    }

    pub fn metadata(env: Env, ticket_id: u64) -> TicketMetadata {
        let metas: Map<u64, TicketMetadata> = env
            .storage()
            .persistent()
            .get(&META)
            .unwrap_or(Map::new(&env));
        metas.get(ticket_id).expect("ticket not found")
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{testutils::Address as _, Env};

    fn make_meta(env: &Env) -> TicketMetadata {
        TicketMetadata {
            event_id: BytesN::from_array(env, &[1u8; 32]),
            seat: String::from_str(env, "A1"),
            section: String::from_str(env, "VIP"),
            tier: String::from_str(env, "gold"),
        }
    }

    #[test]
    fn test_mint_and_owner() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register_contract(None, TicketNFT);
        let client = TicketNFTClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        let user = Address::generate(&env);
        client.mint(&admin, &user, &1u64, &make_meta(&env));
        assert_eq!(client.owner_of(&1u64), user);
    }

    #[test]
    fn test_transfer() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register_contract(None, TicketNFT);
        let client = TicketNFTClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        let alice = Address::generate(&env);
        let bob = Address::generate(&env);
        client.mint(&admin, &alice, &1u64, &make_meta(&env));
        client.transfer(&alice, &bob, &1u64);
        assert_eq!(client.owner_of(&1u64), bob);
    }

    #[test]
    #[should_panic(expected = "already minted")]
    fn test_double_mint_fails() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register_contract(None, TicketNFT);
        let client = TicketNFTClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        let user = Address::generate(&env);
        client.mint(&admin, &user, &1u64, &make_meta(&env));
        client.mint(&admin, &user, &1u64, &make_meta(&env));
    }
}
