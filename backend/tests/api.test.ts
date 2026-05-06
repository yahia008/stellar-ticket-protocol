import request from "supertest";
import { app } from "../src/index";

const VALID_ADDRESS = "G" + "A".repeat(55);

describe("Events API", () => {
  const event = {
    id: "evt-001",
    creator: VALID_ADDRESS,
    maxSupply: 100,
    price: "10000000",
    resaleCapBps: 15000,
    royaltyBps: 500,
    name: "Test Concert",
    description: "A test event",
  };

  it("creates an event", async () => {
    const res = await request(app).post("/api/events").send(event);
    expect(res.status).toBe(201);
    expect(res.body.id).toBe("evt-001");
    expect(res.body.minted).toBe(0);
  });

  it("lists events", async () => {
    const res = await request(app).get("/api/events");
    expect(res.status).toBe(200);
    expect(Array.isArray(res.body)).toBe(true);
  });

  it("gets event by id", async () => {
    const res = await request(app).get("/api/events/evt-001");
    expect(res.status).toBe(200);
    expect(res.body.name).toBe("Test Concert");
  });

  it("returns 404 for unknown event", async () => {
    const res = await request(app).get("/api/events/unknown");
    expect(res.status).toBe(404);
  });

  it("rejects invalid event (bad resaleCapBps)", async () => {
    const res = await request(app).post("/api/events").send({ ...event, resaleCapBps: 5000 });
    expect(res.status).toBe(400);
  });
});

describe("Listings API", () => {
  const listing = {
    ticketId: 1,
    seller: VALID_ADDRESS,
    price: "12000000",
    eventId: "evt-001",
  };

  it("creates a listing", async () => {
    const res = await request(app).post("/api/listings").send(listing);
    expect(res.status).toBe(201);
    expect(res.body.ticketId).toBe(1);
  });

  it("gets listing by ticketId", async () => {
    const res = await request(app).get("/api/listings/1");
    expect(res.status).toBe(200);
    expect(res.body.price).toBe("12000000");
  });

  it("lists all listings", async () => {
    const res = await request(app).get("/api/listings");
    expect(res.status).toBe(200);
    expect(Array.isArray(res.body)).toBe(true);
  });
});

describe("Ownership verification", () => {
  it("returns owns=false for unknown ticket", async () => {
    const res = await request(app).get(`/api/verify/${VALID_ADDRESS}/999`);
    expect(res.status).toBe(200);
    expect(res.body.owns).toBe(false);
  });
});
