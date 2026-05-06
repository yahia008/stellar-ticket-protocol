#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short, Address, BytesN, Env, Map, Symbol,
};

#[contracttype]
#[derive(Clone)]
pub struct Event {
    pub id: BytesN<32>,
    pub creator: Address,
    pub max_supply: u32,
    pub minted: u32,
    /// Price in stroops (1 XLM = 10_000_000 stroops)
    pub price: i128,
    /// Max resale price = original_price * resale_cap_bps / 10000
    pub resale_cap_bps: u32,
    /// Royalty in basis points (e.g. 500 = 5%)
    pub royalty_bps: u32,
}

const EVENTS: Symbol = symbol_short!("EVENTS");
const ADMIN: Symbol = symbol_short!("ADMIN");
const NEXT_ID: Symbol = symbol_short!("NEXT_ID");

#[contract]
pub struct TicketFactory;

#[contractimpl]
impl TicketFactory {
    pub fn initialize(env: Env, admin: Address) {
        assert!(
            !env.storage().instance().has(&ADMIN),
            "already initialized"
        );
        env.storage().instance().set(&ADMIN, &admin);
        env.storage().instance().set(&NEXT_ID, &0u64);
    }

    pub fn create_event(
        env: Env,
        creator: Address,
        event_id: BytesN<32>,
        max_supply: u32,
        price: i128,
        resale_cap_bps: u32,
        royalty_bps: u32,
    ) -> BytesN<32> {
        creator.require_auth();
        assert!(max_supply > 0, "supply must be > 0");
        assert!(price > 0, "price must be > 0");
        assert!(resale_cap_bps >= 10000, "resale cap must be >= 100%");
        assert!(royalty_bps <= 3000, "royalty must be <= 30%");

        let mut events: Map<BytesN<32>, Event> = env
            .storage()
            .persistent()
            .get(&EVENTS)
            .unwrap_or(Map::new(&env));

        assert!(!events.contains_key(event_id.clone()), "event exists");

        let event = Event {
            id: event_id.clone(),
            creator,
            max_supply,
            minted: 0,
            price,
            resale_cap_bps,
            royalty_bps,
        };
        events.set(event_id.clone(), event);
        env.storage().persistent().set(&EVENTS, &events);
        event_id
    }

    /// Returns the next ticket_id and increments minted count.
    pub fn next_ticket_id(env: Env, event_id: BytesN<32>) -> u64 {
        let admin: Address = env.storage().instance().get(&ADMIN).expect("not init");
        admin.require_auth();

        let mut events: Map<BytesN<32>, Event> = env
            .storage()
            .persistent()
            .get(&EVENTS)
            .expect("no events");
        let mut event = events.get(event_id.clone()).expect("event not found");
        assert!(event.minted < event.max_supply, "sold out");

        let mut counter: u64 = env.storage().instance().get(&NEXT_ID).unwrap_or(0);
        let ticket_id = counter;
        counter += 1;
        event.minted += 1;

        events.set(event_id, event);
        env.storage().persistent().set(&EVENTS, &events);
        env.storage().instance().set(&NEXT_ID, &counter);
        ticket_id
    }

    pub fn get_event(env: Env, event_id: BytesN<32>) -> Event {
        let events: Map<BytesN<32>, Event> = env
            .storage()
            .persistent()
            .get(&EVENTS)
            .unwrap_or(Map::new(&env));
        events.get(event_id).expect("event not found")
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{testutils::Address as _, Env};

    fn event_id(env: &Env) -> BytesN<32> {
        BytesN::from_array(env, &[42u8; 32])
    }

    #[test]
    fn test_create_event() {
        let env = Env::default();
        env.mock_all_auths();
        let id = env.register_contract(None, TicketFactory);
        let client = TicketFactoryClient::new(&env, &id);

        let admin = Address::generate(&env);
        let creator = Address::generate(&env);
        client.initialize(&admin);
        client.create_event(&creator, &event_id(&env), &100u32, &10_000_000i128, &15000u32, &500u32);

        let event = client.get_event(&event_id(&env));
        assert_eq!(event.max_supply, 100);
        assert_eq!(event.minted, 0);
        assert_eq!(event.price, 10_000_000);
    }

    #[test]
    fn test_next_ticket_id() {
        let env = Env::default();
        env.mock_all_auths();
        let id = env.register_contract(None, TicketFactory);
        let client = TicketFactoryClient::new(&env, &id);

        let admin = Address::generate(&env);
        let creator = Address::generate(&env);
        client.initialize(&admin);
        client.create_event(&creator, &event_id(&env), &10u32, &10_000_000i128, &15000u32, &500u32);

        let tid0 = client.next_ticket_id(&event_id(&env));
        let tid1 = client.next_ticket_id(&event_id(&env));
        assert_eq!(tid0, 0);
        assert_eq!(tid1, 1);
    }

    #[test]
    #[should_panic(expected = "sold out")]
    fn test_sold_out() {
        let env = Env::default();
        env.mock_all_auths();
        let id = env.register_contract(None, TicketFactory);
        let client = TicketFactoryClient::new(&env, &id);

        let admin = Address::generate(&env);
        let creator = Address::generate(&env);
        client.initialize(&admin);
        client.create_event(&creator, &event_id(&env), &1u32, &10_000_000i128, &15000u32, &500u32);
        client.next_ticket_id(&event_id(&env));
        client.next_ticket_id(&event_id(&env)); // should panic
    }
}
