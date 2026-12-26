// Generated from a prepared pql query (pql-prepare). Do not edit.

import { pqlQuery, type PqlTypedQuery } from "psio/pql-runtime";

/** The variables of the query: what `request` takes. */
export type StatusVariables = Record<string, never>;

/** The data of the answer: what `read` gives as `data`. */
export interface StatusData {
  /**
   * The Bitcoin relay: whether it is set up on this network, the
   * Bitcoin network it follows, the newest block of the chain it
   * selected (its height and its own time), the confirmations a proof
   * needs, the first block a proof may name, and whether it is
   * stopped. Anybody's to see. Answered again each time the relay
   * takes a new newest block, and when it is set up, stopped or told
   * another number of confirmations (the service says its state to
   * everybody; no read).
   */
  relay: {
    /** False until the relay is set up on this network: the rest is empty. */
    ready: boolean;
    /** The Bitcoin network it follows: `bitcoin`, `signet` or `regtest`. */
    network: string;
    /**
     * The height of the newest block of the chain the relay selected
     * (the one with the most work from its trusted block).
     */
    height: number;
    /** That block's own time, as its header says it (seconds since 1970). */
    time: number;
    /** The confirmations a block needs before a proof in it counts. */
    required: number;
    /**
     * The height of the relay's trusted block: the first block a proof
     * may name.
     */
    first: number;
    /** The relay is stopped: no header is taken and no proof counts. */
    paused: boolean;
    /** Why it stopped, in the service's words; empty while it runs. */
    reason: string;
  } | null;
  /**
   * The newest blocks of the chain the relay selected, newest first:
   * at most 100. Each with its height, its hash, its own time, how
   * deep it is, and whether a proof may name it yet. Anybody's to see.
   * Answered again as the relay takes each block, and when a fork with
   * more work puts other blocks in their place (the service says each
   * block to everybody; no read).
   */
  headers: {
    height: number;
    /** The block's hash as Bitcoin shows it. */
    id: string;
    /** The block's own time, as its header says it (seconds since 1970). */
    time: number;
    /** How deep it is: 1 for the newest block. */
    confirmations: number;
    /**
     * A proof may name it: it is the trusted block or after it, and it
     * has the confirmations a proof needs. (Whether the relay is
     * stopped is the relay's to say: `relay.paused`.)
     */
    provable: boolean;
  }[] | null;
}

/** The prepared query as `pqlQuery` takes it (for a page that reads scalars of its own: `pqlQuery(statusArtifact, { scalars })`). */
export const statusArtifact =
  "cHFsYQEqAAAAcAEAABEAAAAAEAgAAAABAAIAAwAEAAUABgAHAAEQBQAAAAEAAgADAAQAFezS0XRw93gCAwAAeyJrIjpbInJlbGF5IiwicmVhZHkiLCJuZXR3b3JrIiwiaGVpZ2h0IiwidGltZSIsInJlcXVpcmVkIiwiZmlyc3QiLCJwYXVzZWQiLCJyZWFzb24iLCJoZWFkZXJzIiwiaGVpZ2h0IiwiaWQiLCJ0aW1lIiwiY29uZmlybWF0aW9ucyIsInByb3ZhYmxlIl0sInUiOlswLDIsMyw0LDUsNiw3LDgsOSwxMCwxMiwxMywxNCwxNSwxNl0sInAiOlsyLDUsMiwxMywyLDE5LDIsMjcsMiwzNCwyLDM5LDIsNDgsMiw1NCwyLDYxLDMsNSwzLDE1LDMsMjIsMywyNSwzLDMwLDMsNDRdLCJ2IjpbXSwibiI6W3siayI6InIiLCJ3Ijo0LCJtIjpbWyJyZWxheSIsMSwtMSwxXSxbImhlYWRlcnMiLDcsLTEsMV1dLCJoIjoxfSx7ImsiOiJvIiwidCI6MiwieiI6MX0seyJrIjoibyIsInQiOjN9LHsiayI6InIiLCJ3Ijo0LCJtIjpbWyJyZWFkeSIsNCwxLDBdLFsibmV0d29yayIsNSwtMSwwXSxbImhlaWdodCIsNiw0LDBdLFsidGltZSIsNiw0LDBdLFsicmVxdWlyZWQiLDYsNCwwXSxbImZpcnN0Iiw2LDQsMF0sWyJwYXVzZWQiLDQsMSwwXSxbInJlYXNvbiIsNSwtMSwwXV0sImgiOjF9LHsiayI6ImIifSx7ImsiOiJzIn0seyJrIjoiaSIsInMiOjR9LHsiayI6Im8iLCJ0Ijo4LCJ6IjoxfSx7ImsiOiJsIiwidCI6OSwidyI6NCwiZiI6LTF9LHsiayI6InIiLCJ3Ijo0LCJtIjpbWyJoZWlnaHQiLDYsNCwwXSxbImlkIiw1LC0xLDBdLFsidGltZSIsNiw0LDBdLFsiY29uZmlybWF0aW9ucyIsNiw0LDBdLFsicHJvdmFibGUiLDQsMSwwXV0sImgiOjF9XSwiZCI6MCwiaCI6MTU1MDc5MjkxNH0=";

/**
 * The query, prepared:
 *
 *     {
 *         relay { ready network height time required first paused reason }
 *         headers { height id time confirmations provable }
 *     }
 */
export const statusQuery: PqlTypedQuery<StatusVariables, StatusData> = /* @__PURE__ */ pqlQuery(statusArtifact);
