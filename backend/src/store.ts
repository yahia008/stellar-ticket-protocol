import { Event, Listing, Ticket } from "./types";

// Simple in-memory store — swap for Redis/DB in production
class Store {
  private events = new Map<string, Event>();
  private tickets = new Map<number, Ticket>();
  private listings = new Map<number, Listing>();

  // Events
  setEvent(event: Event) { this.events.set(event.id, event); }
  getEvent(id: string) { return this.events.get(id); }
  listEvents() { return Array.from(this.events.values()); }

  // Tickets
  setTicket(ticket: Ticket) { this.tickets.set(ticket.id, ticket); }
  getTicket(id: number) { return this.tickets.get(id); }
  getTicketsByOwner(owner: string) {
    return Array.from(this.tickets.values()).filter(t => t.owner === owner);
  }

  // Listings
  setListing(listing: Listing) { this.listings.set(listing.ticketId, listing); }
  getListing(ticketId: number) { return this.listings.get(ticketId); }
  removeListing(ticketId: number) { this.listings.delete(ticketId); }
  listListings() { return Array.from(this.listings.values()); }
}

export const store = new Store();
