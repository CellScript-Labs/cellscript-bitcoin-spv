// SPDX-License-Identifier: MIT
import { readFileSync } from 'node:fs'
import assert from 'node:assert/strict'
const json = file => JSON.parse(readFileSync(file, 'utf8'))
const [option, repeat] = process.argv.slice(2)
const only = option === '--records-only'
const fresh = only ? repeat : option
const dir = fresh ? 'target/fresh-review' : 'target/mixed-review'
const ledger = json(fresh || 'research/failure-abi/signed.json')
const archived = json('research/mixed-bundle/evidence.json')
const current = fresh === 'research/mixed-bundle/current.json'
const saved = current ? 'research/mixed-bundle/current-review.json' : 'research/mixed-bundle/repeat-review.json'
const rows = fresh ? json(only ? saved : `${dir}/evidence.json`) : archived
const previous = json('research/mixed-bundle/repeat-review.json')
assert.equal(rows.length, 7)
for (const [i, r] of rows.entries()) {
  const [group, step] = r.step.split('-')
  const ref = ledger.cellscript[group][step]
  assert.equal(r.bytes, [1528,1087,1528,544,1528,1559,544][i])
  assert.deepEqual(r.witness_bytes, ref.tx.witnesses.map(w => (w.length - 2) / 2))
  assert.deepEqual(r.members[0], [step === 'created' ? 'output' : 'input',0])
  assert.equal(r.members.length, [4,4,6,4,4,8,4][i])
  assert.equal(r.transaction, ref.tx_hash)
  assert.equal(ref.status.status, 'committed')
  assert.equal(r.compiler_artifacts, 1)
  assert.equal(r.developer, 'compiled-source')
  assert.equal(r.architect, 'independent')
  assert.equal(r.stale_commitments_rejected_per_mode, ref.tx.witnesses.length)
  assert.equal(r.wrong_script_rejected, true)
  if (fresh) {
    assert.equal(archived[i].step, r.step)
    assert.notEqual(archived[i].transaction, r.transaction)
    assert.notEqual(archived[i].sha256, r.sha256)
    assert.deepEqual(archived[i].witness_bytes, r.witness_bytes)
  }
  if (current) {
    assert.notEqual(previous[i].transaction, r.transaction)
    assert.notEqual(previous[i].sha256, r.sha256)
  }
  if (only) continue
  const meta = json(`${dir}/metadata.json`)
  assert.equal(meta.runtime.proof_plan.length, 45)
  const effects = meta.actions[0].effects
  assert.equal(effects.context_reads.length, 10)
  assert.deepEqual(effects.process_ops, ['exec'])
  for (const mode of ['developer','architect']) {
    const sdk = await import(`../../${dir}/${mode}-sdk/src/index.ts`)
    assert.equal(sdk.encodeEntryWitness('action', 'verify', []).length, 0)
    const checked = json(`${dir}/${r.step}-${mode}.json`)
    assert.deepEqual(checked.roles.map(role => [role.location,role.index]), r.members)
    assert.deepEqual(checked.artifacts[0].deployment.script, r.recipe.actions[r.step].entry.script)
    const raw = checked.transaction.witnesses.map(w => w.raw.bytes)
    assert.deepEqual(raw.map(w => (w.length - 2) / 2), r.witness_bytes)
    const first = Buffer.from(raw[0].slice(2), 'hex')
    assert.equal(first.readUInt32LE(4), 16)
    assert.equal(first.readUInt32LE(8), 85)
    assert.equal(first.readUInt32LE(12), 85)
    assert.equal(first.readUInt32LE(16), 65)
    if (first.length > 85) assert.equal(first.readUInt32LE(85), first.length - 89)
    assert.deepEqual(raw, ref.tx.witnesses)
  }
}
console.log(option === '--records-only' ? 'Saved receipts agree.' : 'Both generated SDKs and all witness commitments agree.')
