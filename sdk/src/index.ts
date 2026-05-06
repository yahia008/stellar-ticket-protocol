import {
  Networks,
  TransactionBuilder,
  Operation,
  Asset,
  Keypair,
  BASE_FEE,
  Horizon,
} from "@stellar/stellar-sdk";

export interface StellarTicketConfig {
  horizonUrl: string;
  network: "testnet" | "mainnet";
  nftContractId?: string;
  factoryContractId?: string;
  marketplaceContractId?: string;
}

export class StellarTicketClient {
  private server: Horizon.Server;
  private networkPassphrase: string;
  private config: StellarTicketConfig;

  constructor(config: StellarTicketConfig) {
    this.config = config;
    this.server = new Horizon.Server(config.horizonUrl);
    this.networkPassphrase =
      config.network === "testnet" ? Networks.TESTNET : Networks.PUBLIC;
  }

  /** Build a strict-receive payment transaction for buying a ticket. */
  async buildBuyTicketTx(params: {
    buyerKeypair: Keypair;
    sellerAddress: string;
    ticketAsset: Asset;
    maxSendAmount: string;
    receiveAmount: string;
    memo?: string;
  }) {
    const account = await this.server.loadAccount(
      params.buyerKeypair.publicKey()
    );
    const tx = new TransactionBuilder(account, {
      fee: BASE_FEE,
      networkPassphrase: this.networkPassphrase,
    })
      .addOperation(
        Operation.pathPaymentStrictReceive({
          sendAsset: Asset.native(),
          sendMax: params.maxSendAmount,
          destination: params.sellerAddress,
          destAsset: params.ticketAsset,
          destAmount: params.receiveAmount,
          path: [],
        })
      )
      .setTimeout(30)
      .build();

    tx.sign(params.buyerKeypair);
    return tx;
  }

  /** Build a trustline operation for a ticket asset. */
  async buildTrustlineTx(params: {
    accountKeypair: Keypair;
    ticketAsset: Asset;
  }) {
    const account = await this.server.loadAccount(
      params.accountKeypair.publicKey()
    );
    const tx = new TransactionBuilder(account, {
      fee: BASE_FEE,
      networkPassphrase: this.networkPassphrase,
    })
      .addOperation(
        Operation.changeTrust({ asset: params.ticketAsset })
      )
      .setTimeout(30)
      .build();

    tx.sign(params.accountKeypair);
    return tx;
  }

  /** Submit a signed transaction. */
  async submitTx(tx: Parameters<Horizon.Server["submitTransaction"]>[0]) {
    return this.server.submitTransaction(tx);
  }

  /** Verify ticket ownership via Horizon account data. */
  async verifyOwnership(params: {
    address: string;
    ticketAsset: Asset;
  }): Promise<boolean> {
    try {
      const account = await this.server.loadAccount(params.address);
      return account.balances.some(
        (b) =>
          b.asset_type !== "native" &&
          (b as Horizon.HorizonApi.BalanceLine<"credit_alphanum4" | "credit_alphanum12">)
            .asset_code === params.ticketAsset.getCode() &&
          (b as Horizon.HorizonApi.BalanceLine<"credit_alphanum4" | "credit_alphanum12">)
            .asset_issuer === params.ticketAsset.getIssuer() &&
          parseFloat(b.balance) > 0
      );
    } catch {
      return false;
    }
  }

  /** Calculate royalty split. */
  static calculateRoyalty(salePrice: bigint, royaltyBps: number): { creator: bigint; seller: bigint } {
    const creator = (salePrice * BigInt(royaltyBps)) / 10000n;
    return { creator, seller: salePrice - creator };
  }

  /** Validate resale price against cap. */
  static validateResalePrice(
    listPrice: bigint,
    originalPrice: bigint,
    resaleCapBps: number
  ): boolean {
    const maxPrice = (originalPrice * BigInt(resaleCapBps)) / 10000n;
    return listPrice <= maxPrice;
  }
}

export { Asset, Keypair, Networks } from "@stellar/stellar-sdk";
