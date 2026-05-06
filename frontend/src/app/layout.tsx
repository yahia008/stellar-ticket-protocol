import type { Metadata } from "next";
import { WalletProvider } from "@/context/WalletContext";
import { WalletButton } from "@/components/WalletButton";
import "./globals.css";

export const metadata: Metadata = {
  title: "Stellar Ticket Protocol",
  description: "Decentralized event ticketing on Stellar",
};

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html lang="en">
      <body>
        <WalletProvider>
          <header className="border-b px-6 py-3 flex items-center justify-between">
            <span className="font-bold text-lg">🎟 StellarTicket</span>
            <WalletButton />
          </header>
          <main className="max-w-5xl mx-auto px-4 py-8">{children}</main>
        </WalletProvider>
      </body>
    </html>
  );
}
