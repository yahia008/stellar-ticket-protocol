import { EventCard } from "@/components/EventCard";

const API = process.env.NEXT_PUBLIC_API_URL ?? "http://localhost:3001/api";

async function getEvents() {
  try {
    const res = await fetch(`${API}/events`, { next: { revalidate: 30 } });
    if (!res.ok) return [];
    return res.json();
  } catch {
    return [];
  }
}

export default async function HomePage() {
  const events = await getEvents();

  return (
    <div>
      <h1 className="text-3xl font-bold mb-2">Events</h1>
      <p className="text-gray-600 mb-6">Buy tickets secured by Stellar smart contracts.</p>
      {events.length === 0 ? (
        <p className="text-gray-500">No events yet. Check back soon.</p>
      ) : (
        <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-6">
          {events.map((e: {
            id: string; name: string; description: string;
            price: string; maxSupply: number; minted: number; imageUrl?: string;
          }) => (
            <EventCard key={e.id} {...e} />
          ))}
        </div>
      )}
    </div>
  );
}
