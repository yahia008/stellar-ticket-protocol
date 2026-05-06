import React from "react";
import { render, screen, fireEvent } from "@testing-library/react";
import "@testing-library/jest-dom";
import { EventCard } from "../src/components/EventCard";

describe("EventCard", () => {
  const baseProps = {
    id: "evt-1",
    name: "Stellar Summit",
    description: "A blockchain conference",
    price: "10000000",
    maxSupply: 100,
    minted: 40,
  };

  it("renders event name and price", () => {
    render(<EventCard {...baseProps} />);
    expect(screen.getByText("Stellar Summit")).toBeInTheDocument();
    expect(screen.getByText("1.00 XLM")).toBeInTheDocument();
  });

  it("shows remaining tickets", () => {
    render(<EventCard {...baseProps} />);
    expect(screen.getByText("60 left")).toBeInTheDocument();
  });

  it("calls onBuy with event id when clicked", () => {
    const onBuy = jest.fn();
    render(<EventCard {...baseProps} onBuy={onBuy} />);
    fireEvent.click(screen.getByRole("button", { name: /buy ticket/i }));
    expect(onBuy).toHaveBeenCalledWith("evt-1");
  });

  it("disables buy button when sold out", () => {
    render(<EventCard {...baseProps} minted={100} />);
    expect(screen.getByRole("button")).toBeDisabled();
    expect(screen.getByText("Sold Out")).toBeInTheDocument();
  });
});
