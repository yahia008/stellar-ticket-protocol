import { Router, Request, Response } from "express";
import { z } from "zod";
import { store } from "./store";
import { checkRateLimit } from "./anti-bot";
import { Event, Listing } from "./types";

export const router = Router();

// --- Events ---
const CreateEventSchema = z.object({
  id: z.string().min(1),
  creator: z.string().min(56).max(56),
  maxSupply: z.number().int().positive(),
  price: z.string(),
  resaleCapBps: z.number().int().min(10000),
  royaltyBps: z.number().int().min(0).max(3000),
  name: z.string().min(1),
  description: z.string(),
  imageUrl: z.string().url().optional(),
});

router.post("/events", (req: Request, res: Response) => {
  const parsed = CreateEventSchema.safeParse(req.body);
  if (!parsed.success) {
    res.status(400).json({ error: parsed.error.flatten() });
    return;
  }
  const event: Event = { ...parsed.data, minted: 0 };
  store.setEvent(event);
  res.status(201).json(event);
});

router.get("/events", (_req: Request, res: Response) => {
  res.json(store.listEvents());
});

router.get("/events/:id", (req: Request, res: Response) => {
  const event = store.getEvent(req.params.id);
  if (!event) { res.status(404).json({ error: "not found" }); return; }
  res.json(event);
});

// --- Tickets ---
router.get("/tickets/:id", (req: Request, res: Response) => {
  const ticket = store.getTicket(Number(req.params.id));
  if (!ticket) { res.status(404).json({ error: "not found" }); return; }
  res.json(ticket);
});

router.get("/wallets/:address/tickets", (req: Request, res: Response) => {
  const rl = checkRateLimit(req.params.address);
  if (!rl.allowed) {
    res.status(429).json({ error: rl.reason });
    return;
  }
  res.json(store.getTicketsByOwner(req.params.address));
});

// --- Marketplace ---
const ListingSchema = z.object({
  ticketId: z.number().int().nonnegative(),
  seller: z.string().min(56).max(56),
  price: z.string(),
  eventId: z.string().min(1),
});

router.post("/listings", (req: Request, res: Response) => {
  const parsed = ListingSchema.safeParse(req.body);
  if (!parsed.success) {
    res.status(400).json({ error: parsed.error.flatten() });
    return;
  }

  const rl = checkRateLimit(parsed.data.seller);
  if (!rl.allowed) {
    res.status(429).json({ error: rl.reason });
    return;
  }

  const listing: Listing = { ...parsed.data, listedAt: Date.now() };
  store.setListing(listing);
  res.status(201).json(listing);
});

router.get("/listings", (_req: Request, res: Response) => {
  res.json(store.listListings());
});

router.get("/listings/:ticketId", (req: Request, res: Response) => {
  const listing = store.getListing(Number(req.params.ticketId));
  if (!listing) { res.status(404).json({ error: "not found" }); return; }
  res.json(listing);
});

router.delete("/listings/:ticketId", (req: Request, res: Response) => {
  store.removeListing(Number(req.params.ticketId));
  res.status(204).send();
});

// --- Ownership verification (for metaverse access) ---
router.get("/verify/:address/:ticketId", (req: Request, res: Response) => {
  const ticket = store.getTicket(Number(req.params.ticketId));
  const owns = ticket?.owner === req.params.address;
  res.json({ owns, ticket: owns ? ticket : null });
});
