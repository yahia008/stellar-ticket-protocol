"use client";
import { useEffect, useState } from "react";
import { useWallet } from "@/context/WalletContext";

interface Ticket {
  id: number;
  eventId: string;
  seat: string;
  section: string;
  tier: string;
}

const API = process.env.NEXT_PUBLIC_API_URL ?? "http://localhost:3001/api";

export default function MyTicketsPage() {
  const { address, connected } = useWallet();
  const [tickets, setTickets] = useState<Ticket[]>([]);
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    if (!address) return;
    setLoading(true);
    fetch(`${API}/wallets/${address}/tickets`)
      .then((r) => r.json())
      .then(setTickets)
      .catch(() => setTickets([]))
      .finally(() => setLoading(false));
  }, [address]);

  if (!connected) {
    return <p className="text-gray-500">Connect your wallet to view your tickets.</p>;
  }

  return (
    <div>
      <h1 className="text-3xl font-bold mb-6">My Tickets</h1>
      {loading && <p>Loading…</p>}
      {!loading && tickets.length === 0 && (
        <p className="text-gray-500">You don&apos;t own any tickets yet.</p>
      )}
      <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
        {tickets.map((t) => (
          <div key={t.id} className="border rounded-lg p-4">
            <p className="font-semibold">Ticket #{t.id}</p>
            <p className="text-sm text-gray-600">Event: {t.eventId}</p>
            <p className="text-sm text-gray-600">
              {t.section} — Seat {t.seat} ({t.tier})
            </p>
          </div>
        ))}
      </div>
    </div>
  );
}
