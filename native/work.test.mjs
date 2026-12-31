import { test } from 'node:test'
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { genesis } from './nodes.mjs'
import { verifyRegtestWork } from './work.mjs'
// First 80 bytes returned by each pinned daemon for its regtest genesis.
const base = '01000000' + '00'.repeat(32)
const vectors = {
  doge: [
    base +
      '696ad20e2dd4365c7459b4a4a5af743d5e92c6da3229e6532cd605f6533f2a5bdae5494dffff7f2002000000',
    '667b7aae14c3a8a5735184a7ad8bced86ec6340ef2cddedbda880bd5d1a6686a',
  ],
  ltc: [
    base +
      'd9ced4ed1130f7b7faad9be25323ffafa33232a17c3edf6cfd97bee6bafbdd97dae5494dffff7f2000000000',
    '5adbca3495032eb0f2344f78ad238a3abb56d335b1680f5c289276e0d25a3479',
  ],
  bch: [
    base +
      '3ba3edfd7a7b12b27ac72c3e67768f617fc81bc3888a51323a9fb8aa4b1e5e4adae5494dffff7f2002000000',
    genesis.bch,
  ],
}
vectors.btc = vectors.bch
const sha = (b) => createHash('sha256').update(b).digest()
const id = (b) => sha(sha(b)).reverse().toString('hex')
for (const [coin, [hex, digest]] of Object.entries(vectors)) {
  test(
    coin + ' verifies the work digest independently of block identification',
    () => {
      const expectedId = genesis[coin] ?? genesis.bch
      assert.equal(verifyRegtestWork(coin, hex, expectedId).digest, digest)
      assert.throws(() => verifyRegtestWork(coin, hex, '00'.repeat(32)), /ID/)
      assert.throws(
        () => verifyRegtestWork(coin, hex + '00', expectedId),
        /80-byte/,
      )
      const b = Buffer.from(hex, 'hex')
      // Different nonce, correctly computed ID, insufficient work.
      let refused = false
      for (let nonce = 3; nonce < 80; nonce++) {
        b.writeUInt32LE(nonce, 76)
        const block = id(b)
        // For scrypt, specifically require a header that a block-ID check would accept.
        if (['doge', 'ltc'].includes(coin) && block[0] >= '8') continue
        try {
          verifyRegtestWork(coin, b.toString('hex'), block)
        } catch (e) {
          assert.match(e.message, /Insufficient proof/)
          refused = true
          break
        }
      }
      assert(refused)
      b.writeUInt32LE(0x2100ffff, 72)
      assert.throws(
        () => verifyRegtestWork(coin, b.toString('hex'), id(b)),
        /target/,
      )
    },
  )
}
test('auxiliary headers need a parent proof and unknown networks have no fallback', () => {
  const b = Buffer.from(vectors.doge[0], 'hex')
  b.writeUInt32LE(0x101)
  assert.throws(
    () => verifyRegtestWork('doge', b.toString('hex'), id(b)),
    /parent proof/,
  )
  assert.throws(
    () => verifyRegtestWork('other', b.toString('hex'), id(b)),
    /Unknown/,
  )
})
