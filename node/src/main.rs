//! Disposable, local-only replay. Never opens a wallet or a remote RPC endpoint.
use anyhow::{Context, Result, bail, ensure};
use cellscript_tools::ckb_devnet::*;
use ckb_types::{bytes::Bytes, packed, prelude::*};
use secp256k1::{Message, Secp256k1, SecretKey};
use serde_json::{Value, json};
use std::{fs, path::Path, process::Command, thread, time::Duration};

const AMOUNT: u64 = 1000 * SHANNONS;
const SECP: &str = "0x709f3fda12f561cfacf92273c57a98fede188a3f1a59b1f888d113f9cce08649";

fn user(secp_hash: &Value) -> Result<(SecretKey, Value)> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes)?;
    let key = SecretKey::from_byte_array(&bytes)?;
    let pk = key.public_key(&Secp256k1::new()).serialize();
    let lock = json!({"code_hash":secp_hash,"hash_type":"data","args":hex0x(&ckb_hash(&pk)[..20])});
    Ok((key, lock))
}

fn witness(sig: &[u8], output_type: Option<&[u8]>) -> Vec<u8> {
    packed::WitnessArgs::new_builder()
        .lock(Some(Bytes::copy_from_slice(sig)).pack())
        .output_type(output_type.map(Bytes::copy_from_slice).pack())
        .build()
        .as_bytes()
        .to_vec()
}

fn packed_tx(tx: &Value) -> Result<packed::Transaction> {
    Ok(serde_json::from_value::<ckb_jsonrpc_types::Transaction>(tx.clone())?.into())
}

// Each trial signs one contiguous group starting at input zero. Other groups
// carry their own protocol witnesses. There are no extra witnesses.
fn sign(tx: &mut Value, key: &SecretKey, group: usize, output_type: Option<&[u8]>) -> Result<()> {
    let packed = packed_tx(tx)?;
    ensure!(group > 0 && group <= packed.raw().inputs().len() && packed.witnesses().len() == packed.raw().inputs().len());
    let mut bytes = packed.calc_tx_hash().as_slice().to_vec();
    for i in 0..group {
        let w = if i == 0 { witness(&[0; 65], output_type) } else { packed.witnesses().get(i).unwrap().raw_data().to_vec() };
        bytes.extend((w.len() as u64).to_le_bytes());
        bytes.extend(w);
    }
    let (id, sig) = Secp256k1::new().sign_ecdsa_recoverable(&Message::from_digest(ckb_hash(&bytes)), key).serialize_compact();
    let mut signature = sig.to_vec();
    signature.push(i32::from(id) as u8);
    tx["witnesses"][0] = json!(hex0x(&witness(&signature, output_type)));
    Ok(())
}

fn dep(hash: &str, index: u64) -> Value {
    json!({"out_point":out_point(hash,index),"dep_type":"code"})
}
fn secp_dep(genesis: &Value) -> Result<Value> {
    let base = &genesis["transactions"][0];
    ensure!(ckb_hash_hex(&decode_hex(base["outputs_data"][1].as_str().context("secp")?)?) == SECP);
    Ok(json!({"out_point":out_point(genesis["transactions"][1]["hash"].as_str().context("dep groups")?,0),"dep_type":"dep_group"}))
}
fn output(capacity: u64, lock: &Value) -> Value {
    json!({"capacity":format!("0x{capacity:x}"), "lock":lock,"type":null})
}

fn input(tx: &Value, index: u64) -> Value {
    json!({"tx_hash":tx["tx_hash"],"index":index})
}

fn commit(net: &CkbDevnet, tx: &Value, label: &str) -> Result<Value> {
    let dry = net.dry_run(tx).with_context(|| format!("dry run {label}"))?;
    ensure!(dry["cycles"].is_string(), "missing cycles {dry}");
    net.wait_tx_pool_tip(label)?;
    let hash = net.rpc("send_transaction", vec![tx.clone()]).with_context(|| format!("submit {label}"))?;
    let rpc: ckb_jsonrpc_types::Transaction = serde_json::from_value(tx.clone())?;
    let packed: packed::Transaction = rpc.into();
    ensure!(hash == hex0x(packed.calc_tx_hash().as_slice()), "transaction hash mismatch");
    for _ in 0..80 {
        let status = net.rpc("get_transaction", vec![hash.clone()])?;
        let state = &status["tx_status"];
        ensure!(state["status"] != "rejected", "{label}: {state}");
        if state["status"] == "committed" {
            net.wait_tx_pool_tip(label)?;
            let mut committed = status["transaction"].clone();
            ensure!(committed.as_object_mut().context("committed body")?.remove("hash") == Some(hash.clone()));
            ensure!(packed_tx(&committed)?.as_slice() == packed.as_slice(), "committed bytes differ");
            let hash = hash.as_str().context("transaction hash")?;
            for (i, expected) in tx["outputs"].as_array().context("outputs")?.iter().enumerate() {
                let live = net.wait_live_cell(hash, i as u64)?;
                ensure!(live["cell"]["output"] == *expected);
                ensure!(live["cell"]["data"]["content"] == tx["outputs_data"][i]);
            }
            for inp in tx["inputs"].as_array().context("inputs")? {
                let prev = net.rpc("get_live_cell", vec![inp["previous_output"].clone(), json!(false)])?;
                ensure!(prev["status"] != "live");
            }
            eprintln!("{label}: {hash} {}", dry["cycles"]);
            return Ok(json!({"tx_hash":hash, "status":state, "cycles":dry["cycles"], "tx":tx}));
        }
        net.rpc("generate_block", vec![])?;
        thread::sleep(Duration::from_millis(60));
    }
    bail!("{label} did not commit")
}

#[path = "../../src/vectors.rs"]
mod vectors;
use vectors::Chain;

const RUST: &str = "target/upstream.elf";
const PARENT: &str = "target/artifacts/client.elf";
const PROOF: &str = "target/artifacts/proofs.elf";
const PROOF_HASH: &str = "0x623f381efe48c4c50e22e321b6f1edb0b4c885b6d0bf41bee630cb7e061fad2a";
const RUST_HASH: &str = "0x43a40eaa3f3543c7ee319f9d8f096241c7d12e5988b4defc835bcbdfea8d98df";

fn files(mixed: bool) -> Vec<&'static str> {
    if mixed { vec![PARENT, PROOF] } else { vec![RUST] }
}

fn typed(lock: &Value, ty: &Value) -> Value {
    let mut out = output(AMOUNT, lock);
    out["type"] = ty.clone();
    out
}
fn type_for(first: &packed::CellInput, hash: &str, flags: u8) -> Value {
    let mut args = ckb_hash(&[first.as_slice(), &4u64.to_le_bytes()].concat()).to_vec();
    args.extend([3, flags]);
    json!({"code_hash":hash,"hash_type":"data2","args":hex0x(&args)})
}

struct Experiment<'a> {
    net: &'a CkbDevnet,
    deploy: &'a Value,
    key: &'a SecretKey,
    lock: &'a Value,
    secp: &'a Value,
    mixed: bool,
    hash: String,
}
impl Experiment<'_> {
    fn deps(&self, proof: bool) -> Result<Vec<Value>> {
        let deployed = committed_transaction_hash(self.deploy)?;
        let mut deps = vec![dep(deployed, 0)];
        if self.mixed && proof {
            deps.push(dep(deployed, 3));
        }

        deps.push(self.secp.clone());
        Ok(deps)
    }
    fn run(&self, c: &Chain) -> Result<Value> {
        let main = c.flags == 0;
        let mut controls = serde_json::Map::new();
        let seal = |tx: &mut Value, proof: Option<&[u8]>| -> Result<()> {
            let n = tx["inputs"].as_array().context("input list")?.len();
            sign(tx, self.key, n, proof)
        };
        let invalid = |mut tx: Value, proof: Option<&[u8]>, label: &str, source: &str, exit: i64| {
            seal(&mut tx, proof)?;
            self.net.dry_run_rejects(&tx, label, Some(source), Some(&self.hash), Some(exit))
        };
        let unsigned = |tx: &Value, label: &str| self.net.dry_run_rejects(tx, label, Some("Inputs[0].Lock"), Some(SECP), Some(-2));
        let initial = c.initial();
        let data = initial.iter().map(|v| hex0x(v)).collect();
        let mut tx = transaction(
            &[input(self.deploy, if main { 1 } else { 2 })],
            vec![output(AMOUNT, self.lock); 4],
            data,
            self.deps(true)?,
            vec!["0x".into()],
            vec![],
        )?;
        let ty = type_for(&packed_tx(&tx)?.raw().inputs().get(0).context("first input")?, &self.hash, c.flags);
        let cell = typed(self.lock, &ty);
        tx["outputs"] = json!(vec![cell.clone(); 4]);
        let bootstrap = c.bootstrap();
        let create = "Outputs[0].Type";
        let spend = "Inputs[0].Type";
        controls.insert("unsigned_create".into(), unsigned(&tx, "unsigned bootstrap")?);
        let mut bad = tx.clone();
        for out in bad["outputs"].as_array_mut().unwrap() {
            let mut args = decode_hex(out["type"]["args"].as_str().unwrap())?;
            args[0] ^= 1;
            out["type"]["args"] = json!(hex0x(&args));
        }
        controls.insert("id".into(), invalid(bad, Some(&bootstrap), "wrong bootstrap identity", create, 35)?);
        let mut bad = tx.clone();
        bad["outputs_data"][0] = json!("0x01");
        controls.insert("info".into(), invalid(bad, Some(&bootstrap), "wrong initial tip", create, 37)?);
        let mut bad = tx.clone();
        let mut wrong = initial[2].clone();
        wrong[1] ^= 1;
        bad["outputs_data"][2] = json!(hex0x(&wrong));
        controls.insert("client".into(), invalid(bad, Some(&bootstrap), "wrong tip hash", create, 40)?);
        let mut invalid_height = bootstrap.clone();
        invalid_height[0] ^= 1;
        controls.insert("height".into(), invalid(tx.clone(), Some(&invalid_height), "height outside retarget boundary", create, 105)?);
        let mut nonce = bootstrap.clone();
        nonce[83] ^= 1;
        controls.insert("pow".into(), invalid(tx.clone(), Some(&nonce), "wrong proof of work", create, 106)?);
        if self.mixed {
            let mut bad = tx.clone();
            bad["cell_deps"].as_array_mut().unwrap().remove(1);
            controls.insert("delegate".into(), invalid(bad, Some(&bootstrap), "no bootstrap verifier", create, 5)?);
        }
        seal(&mut tx, Some(&bootstrap))?;
        let created = commit(self.net, &tx, "signed bootstrap")?;
        let all = |source: &Value| (0..4).map(|i| input(source, i)).collect::<Vec<_>>();
        let mut reset = transaction(
            &all(&created),
            vec![cell.clone(); 4],
            initial.iter().map(|v| hex0x(v)).collect(),
            self.deps(false)?,
            vec!["0x".into(); 4],
            vec![],
        )?;
        reset["outputs_data"][0] = json!("0x01");
        let partial = transaction(
            &all(&created)[..3],
            vec![output(3 * AMOUNT, self.lock)],
            vec!["0x".into()],
            self.deps(false)?,
            vec!["0x".into(); 3],
            vec![],
        )?;
        controls.insert("partial".into(), invalid(partial, None, "partial destruction", spend, 47)?);
        let mut out = json!({"created":created});
        let inputs = if main {
            controls.insert("reset".into(), invalid(reset, None, "reset outside testnet", spend, 16)?);
            let tip = committed_transaction_hash(&created)?;
            let mut deps = self.deps(true)?;
            deps.insert(1, dep(tip, 1));
            let mut update = transaction(
                &[input(&created, 0), input(&created, 2)],
                vec![cell.clone(); 2],
                vec!["0x01".into(), hex0x(&c.client(1, 1))],
                deps,
                vec!["0x".into(); 2],
                vec![],
            )?;
            let extension = c.update(1);
            controls.insert("unsigned_update".into(), unsigned(&update, "unsigned update")?);
            let mut bad = update.clone();
            bad["cell_deps"].as_array_mut().unwrap().remove(1);
            controls.insert("missing_tip".into(), invalid(bad, Some(&extension), "missing tip dep", spend, 55)?);
            let mut wrong = extension.clone();
            wrong[20] ^= 1;
            controls.insert("discontinuous".into(), invalid(update.clone(), Some(&wrong), "unlinked header", spend, 106)?);
            let mut wrong = extension.clone();
            *wrong.last_mut().unwrap() ^= 1;
            controls.insert("mmr".into(), invalid(update.clone(), Some(&wrong), "wrong previous MMR peak", spend, 114)?);
            seal(&mut update, Some(&extension))?;
            let updated = commit(self.net, &update, "advance to height 828577")?;
            let mut deps = self.deps(true)?;
            deps.insert(1, dep(tip, 3));
            let mut reorg = transaction(
                &[input(&updated, 0), input(&updated, 1), input(&created, 1)],
                vec![cell.clone(); 3],
                vec!["0x00".into(), hex0x(&c.client(0, 2)), hex0x(&c.client(1, 2))],
                deps,
                vec!["0x".into(); 3],
                vec![],
            )?;
            controls.insert("unsigned_reorg".into(), unsigned(&reorg, "unsigned regrouping")?);
            let mut weak = reorg.clone();
            for i in 0..2 {
                weak["outputs_data"][i + 1] = json!(hex0x(&c.client(i as u8, 1)));
            }
            controls.insert("work".into(), invalid(weak, Some(&extension), "equal chain work", spend, 64)?);
            let batch = c.update(2);
            let mut missing = reorg.clone();
            missing["cell_deps"].as_array_mut().unwrap().remove(1);
            controls.insert("fork".into(), invalid(missing, Some(&batch), "missing fork client", spend, 79)?);
            seal(&mut reorg, Some(&batch))?;
            let reorganized = commit(self.net, &reorg, "reorganization path to 828578")?;
            let inputs = vec![input(&reorganized, 0), input(&reorganized, 1), input(&reorganized, 2), input(&created, 3)];
            out["updated"] = updated;
            out["reorganized"] = reorganized;
            inputs
        } else {
            controls.insert("unsigned_reset".into(), unsigned(&reset, "unsigned reset")?);
            seal(&mut reset, None)?;
            let reset = commit(self.net, &reset, "reset complete testnet group")?;
            let inputs = all(&reset);
            out["reset"] = reset;
            inputs
        };
        let mut destroy = transaction(
            &inputs,
            vec![output(4 * AMOUNT, self.lock)],
            vec!["0x".into()],
            self.deps(false)?,
            vec!["0x".into(); 4],
            vec![],
        )?;
        controls.insert("unsigned_destroy".into(), unsigned(&destroy, "unsigned destruction")?);
        seal(&mut destroy, None)?;
        out["destroyed"] = commit(self.net, &destroy, "destroy complete client group")?;
        out["checks"] = Value::Object(controls);
        Ok(out)
    }
}
fn run(net: &mut CkbDevnet, genesis: &Value, key: &SecretKey, lock: &Value, mixed: bool) -> Result<Value> {
    let code = files(mixed).into_iter().map(fs::read).collect::<std::io::Result<Vec<_>>>()?;
    ensure!(ckb_hash_hex(code.last().context("verifier")?) == if mixed { PROOF_HASH } else { RUST_HASH });
    let mut outputs = vec![output((code[0].len() as u64 + 100) * SHANNONS, lock), output(4 * AMOUNT, lock), output(4 * AMOUNT, lock)];
    let mut data = vec![hex0x(&code[0]), "0x".into(), "0x".into()];
    if mixed {
        outputs.push(output((code[1].len() as u64 + 100) * SHANNONS, lock));
        data.push(hex0x(&code[1]));
    }
    let min = 8 * AMOUNT + code.iter().map(|b| (b.len() as u64 + 100) * SHANNONS).sum::<u64>();
    let funding = net.collect_spendable(min + AMOUNT)?;
    let cells = funding_cells(&funding);
    let total = funding["total_capacity"].as_u64().context("funding")?;
    outputs.push(output(total - min, lock));
    data.push("0x".into());
    let always = always_success_dep(genesis["transactions"][0]["hash"].as_str().context("genesis")?);
    let tx = transaction(cells, outputs, data, vec![always], vec!["0x".into(); cells.len()], vec![])?;
    let mut deploy = commit(net, &tx, "deploy client programs")?;
    let secp = secp_dep(genesis)?;
    let trial = Experiment { net, deploy: &deploy, key, lock, secp: &secp, mixed, hash: ckb_hash_hex(&code[0]) };
    let main = trial.run(&Chain::mainnet())?;
    let test = trial.run(&Chain::testnet())?;
    deploy["tx"]["outputs_data"][0] = Value::Null;
    if mixed {
        deploy["tx"]["outputs_data"][3] = Value::Null;
    }
    Ok(
        json!({"deployment":deploy,"mainnet_headers":main,"testnet_genesis":test,"sha256":code.iter().map(|b|sha256_hex(b)).collect::<Vec<_>>()}),
    )
}
fn main() -> Result<()> {
    let repo = Path::new(".deps/ckb").canonicalize()?;
    let binary = Path::new(&std::env::var("CKB_BIN")?).canonicalize()?;
    let version = Command::new(&binary).arg("--version").output()?;
    let version = String::from_utf8(version.stdout)?;
    let pin = include_str!("../ckb.rev").trim();
    ensure!(version.starts_with(&format!("ckb 0.207.0 ({} ", &pin[..7])), "unexpected CKB version {version}");
    ensure!(version.contains("(f7fa443 "));
    let dir = fs::canonicalize(std::env::var("RUN_DIR")?)?;
    let mut net = CkbDevnet::new(repo, binary.clone(), dir.clone())?;
    net.start()?;
    let genesis = net.get_block_by_number(0)?;

    let (key, lock) = user(&json!(SECP))?;
    let reference = run(&mut net, &genesis, &key, &lock, false)?;
    let mixed = run(&mut net, &genesis, &key, &lock, true)?;
    let report = json!({"ckb":version.trim(),"revision":pin,"binary_sha256":sha256_hex(&fs::read(binary)?),
        "genesis":genesis["header"]["hash"],"original":reference,"cellscript":mixed});
    fs::write(dir.join("signed.json"), serde_json::to_string_pretty(&report)? + "\n")?;
    Ok(())
}
#[cfg(test)]
mod receipts;
