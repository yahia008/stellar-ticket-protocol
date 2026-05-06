export interface Event {
  id: string;
  creator: string;
  maxSupply: number;
  minted: number;
  price: string; // in stroops
  resaleCapBps: number;
  royaltyBps: number;
  name: string;
  description: string;
  imageUrl?: string;
}

export interface Ticket {
  id: number;
  eventId: string;
  owner: string;
  seat: string;
  section: string;
  tier: string;
}

export interface Listing {
  ticketId: number;
  seller: string;
  price: string;
  eventId: string;
  listedAt: number;
}

export interface PurchaseRequest {
  buyerAddress: string;
  ticketId: number;
  maxPrice: string;
  captchaToken: string;
}
