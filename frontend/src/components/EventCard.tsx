import React from "react";

interface EventCardProps {
  id: string;
  name: string;
  description: string;
  price: string; // stroops
  maxSupply: number;
  minted: number;
  imageUrl?: string;
  onBuy?: (eventId: string) => void;
}

export function EventCard({
  id, name, description, price, maxSupply, minted, imageUrl, onBuy,
}: EventCardProps) {
  const xlmPrice = (Number(price) / 10_000_000).toFixed(2);
  const remaining = maxSupply - minted;
  const soldOut = remaining === 0;

  return (
    <article className="border rounded-lg overflow-hidden shadow-sm hover:shadow-md transition-shadow">
      {imageUrl && (
        <img src={imageUrl} alt={name} className="w-full h-40 object-cover" />
      )}
      <div className="p-4">
        <h2 className="text-lg font-semibold">{name}</h2>
        <p className="text-sm text-gray-600 mt-1 line-clamp-2">{description}</p>
        <div className="mt-3 flex items-center justify-between">
          <span className="font-bold text-blue-700">{xlmPrice} XLM</span>
          <span className="text-xs text-gray-500">
            {soldOut ? "Sold out" : `${remaining} left`}
          </span>
        </div>
        <button
          onClick={() => onBuy?.(id)}
          disabled={soldOut}
          className="mt-3 w-full py-2 bg-blue-600 hover:bg-blue-700 disabled:opacity-40 text-white rounded font-medium text-sm"
          aria-label={`Buy ticket for ${name}`}
        >
          {soldOut ? "Sold Out" : "Buy Ticket"}
        </button>
      </div>
    </article>
  );
}
