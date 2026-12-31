import { test } from 'node:test'
import assert from 'node:assert/strict'
import { isolatedNodes, genesis } from './nodes.mjs'
import { relay } from './relay.mjs'
test(
  'selected headers and non-coinbase proofs on three Core regtests',
  { skip: !process.env.PIT_COINS },
  async () => {
    const { rpc, close } = await isolatedNodes(process.env.PIT_COINS)
    try {
      for (const coin of Object.keys(genesis)) {
        const r = relay(coin, rpc)
        const a = await r.call('getnewaddress')
        const id = await r.call('sendtoaddress', a, 1)
        await r.call('generatetoaddress', 1, a)
        await assert.rejects(r.prove(id), /two confirmations/)
        await r.call('generatetoaddress', 1, a)
        const proof = await r.prove(id)
        assert.equal(proof.network, coin)
        assert.ok(proof.path.length > 0)
        const [tip, paid] = await r.recent()
        assert.equal(paid.id, proof.block)
        assert.equal(tip.prev, paid.id)
        assert.equal(
          paid.work.algorithm,
          coin === 'bch' ? 'sha256d' : 'scrypt-1024-1-1',
        )
        await assert.rejects(r.current({ ...proof, header: '00'.repeat(80) }))
        await assert.rejects(r.current({ ...proof, network: 'btc' }))
        await assert.rejects(r.current({ ...proof, block: '0'.repeat(64) }))
        await r.call('invalidateblock', proof.block)
        await assert.rejects(r.current(proof))
        console.log(
          coin,
          'proof, depth, stale header and network binding passed',
        )
      }
    } finally {
      await close()
    }
  },
)
