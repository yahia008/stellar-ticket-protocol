import { StellarTicketClient } from "../src/index";

describe("StellarTicketClient static utils", () => {
  describe("calculateRoyalty", () => {
    it("calculates 5% royalty correctly", () => {
      const { creator, seller } = StellarTicketClient.calculateRoyalty(10_000_000n, 500);
      expect(creator).toBe(500_000n);
      expect(seller).toBe(9_500_000n);
    });

    it("calculates 0% royalty", () => {
      const { creator, seller } = StellarTicketClient.calculateRoyalty(10_000_000n, 0);
      expect(creator).toBe(0n);
      expect(seller).toBe(10_000_000n);
    });

    it("creator + seller = sale price", () => {
      const price = 7_777_777n;
      const { creator, seller } = StellarTicketClient.calculateRoyalty(price, 333);
      expect(creator + seller).toBe(price);
    });
  });

  describe("validateResalePrice", () => {
    it("allows price at cap", () => {
      // 150% of 10_000_000 = 15_000_000
      expect(StellarTicketClient.validateResalePrice(15_000_000n, 10_000_000n, 15000)).toBe(true);
    });

    it("allows price below cap", () => {
      expect(StellarTicketClient.validateResalePrice(10_000_000n, 10_000_000n, 15000)).toBe(true);
    });

    it("rejects price above cap", () => {
      expect(StellarTicketClient.validateResalePrice(15_000_001n, 10_000_000n, 15000)).toBe(false);
    });

    it("rejects 200% when cap is 150%", () => {
      expect(StellarTicketClient.validateResalePrice(20_000_000n, 10_000_000n, 15000)).toBe(false);
    });
  });
});
