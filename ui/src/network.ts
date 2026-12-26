import { number, time } from "./format";
import type { Relay, Overview } from "./status";

export const name = "Bitcoin relay";
export function overview(relay: Relay): Overview {
    return {
        stats: [
            ["Selected height", number(relay.height), time(relay.time)],
            ["Confirmations needed", number(relay.required), "Including the block itself"],
            ["First trusted block", number(relay.first), relay.network],
        ],
        details: [["Relay state", relay.paused ? "Paused" : "Configured"], ["Network", relay.network]],
        heading: "Recent block headers",
        columns: ["Height", "Confirmations", "Proof status", "Bitcoin block hash", "Block time"],
        cells: header => [
            number(header.height), number(header.confirmations),
            relay.paused ? "Paused" : header.provable ? "Depth reached" : "Waiting",
            header.id, time(header.time),
        ],
    };
}
