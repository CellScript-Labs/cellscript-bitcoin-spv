use super::*;
use secp256k1::ecdsa::{RecoverableSignature, RecoveryId};
use std::collections::BTreeSet;

const GENESIS: &str = "0xb1308c5915db1ae2ed1511f83daf95224bbdef11e226d7054b5720b9efee90d5";
const SECP_GROUP: &str = "0x9343826020c05fa36ed85c9d1c7d160f961f72368476ae040772bf8a4cb9d3ac";
const BASE: &str = "0xf45444cf5da12e571a468cb521b52ba1e0b79adfb1ca7b42ab925b0c5dc6fc7e";

fn group() -> Value {
    json!({"out_point":out_point(SECP_GROUP,0),"dep_type":"dep_group"})
}
fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}
fn u64_hex(v: &Value) -> Result<u64> {
    Ok(u64::from_str_radix(v.as_str().context("hex field")?.strip_prefix("0x").context("hex prefix")?, 16)?)
}
fn link(tx: &Value, index: usize, from: &Value, slot: u64) -> Result<()> {
    ensure!(tx["inputs"][index] == json!({"previous_output":out_point(committed_transaction_hash(from)?,slot),"since":"0x0"}));
    Ok(())
}
fn committed(record: &Value, tx: &Value, seen: &mut BTreeSet<String>) -> Result<()> {
    ensure!(record["status"]["status"] == "committed" && u64_hex(&record["cycles"])? > 0);
    ensure!(decode_hex(record["status"]["block_hash"].as_str().context("block hash")?)?.len() == 32);
    let packed = packed_tx(tx)?;
    ensure!(packed.raw().inputs().len() == packed.witnesses().len());
    ensure!(packed.raw().outputs().len() == packed.raw().outputs_data().len());
    let hash = hex0x(packed.calc_tx_hash().as_slice());
    ensure!(hash == record["tx_hash"] && seen.insert(hash));
    Ok(())
}
// Rebuild SighashAll directly from serialized witnesses. Replace only the lock
// payload with zeros, preserving any protocol-specific output_type field.
fn signature(tx: &Value, owner: &Value, group_len: usize, expected_output: Option<&[u8]>) -> Result<()> {
    let tx = packed_tx(tx)?;
    ensure!(group_len > 0 && group_len <= tx.raw().inputs().len() && tx.witnesses().len() == tx.raw().inputs().len());
    let first = tx.witnesses().get(0).context("witness")?.raw_data();
    let args = packed::WitnessArgs::from_slice(&first)?;
    ensure!(args.input_type().is_none() && args.output_type().to_opt().map(|v| v.raw_data()).as_deref() == expected_output);
    let bytes = args.lock().to_opt().context("signature")?.raw_data();
    ensure!(bytes.len() == 65);
    let sig = RecoverableSignature::from_compact(&bytes[..64], RecoveryId::try_from(i32::from(bytes[64]))?)?;
    let mut digest = tx.calc_tx_hash().as_slice().to_vec();
    let mut first = first.to_vec();
    let start = u32::from_le_bytes(first[4..8].try_into()?) as usize + 4;
    ensure!(first.get(start..start + 65) == Some(bytes.as_ref()));
    first[start..start + 65].fill(0);
    digest.extend((first.len() as u64).to_le_bytes());
    digest.extend(first);
    for i in 1..group_len {
        let w = tx.witnesses().get(i).context("group witness")?.raw_data();
        ensure!(w.is_empty());
        digest.extend((w.len() as u64).to_le_bytes());
    }
    let key = Secp256k1::new().recover_ecdsa(&Message::from_digest(ckb_hash(&digest)), &sig)?;
    ensure!(*owner == json!({"code_hash":SECP,"hash_type":"data","args":hex0x(&ckb_hash(&key.serialize())[..20])}));
    Ok(())
}

fn rejected(entry: &Value, source: &str, hash: &str, exit: i64) -> Result<()> {
    ensure!(entry["status"] == "rejected" && entry["matched_expected"] == true);
    ensure!(entry["expected"] == json!({"source":source,"data_hash":hash,"error_code":exit}));
    let reason = entry["reason"].as_str().context("reason")?;
    ensure!(reason.contains(source) && reason.contains(&hash[2..]) && reason.contains(&format!("error code {exit} ")));
    Ok(())
}

fn identity(report: &Value) -> Result<()> {
    ensure!(report["genesis"] == GENESIS && report["revision"] == include_str!("../ckb.rev").trim());
    ensure!(report["ckb"].as_str().context("version")?.starts_with("ckb 0.207.0 (f7fa443 "));
    ensure!(decode_hex(report["binary_sha256"].as_str().context("binary hash")?)?.len() == 32);
    Ok(())
}
#[test]
fn saved() -> Result<()> {
    let mut costs = json!({});
    for path in ["docs/signed.json", "research/mixed-bundle/repeat.json", "research/mixed-bundle/current.json"] {
        let report: Value = serde_json::from_slice(&fs::read(root().join(path))?)?;
        verify(&report)?;
        costs[path] = signed_costs(&report)?;
    }
    let expected: Value = serde_json::from_slice(&fs::read(root().join("docs/signed-costs.json"))?)?;
    ensure!(costs == expected);
    Ok(())
}

fn signed_costs(report: &Value) -> Result<Value> {
    let mut rows = Vec::new();
    for (chain, steps) in [
        ("mainnet_headers", &["created", "updated", "reorganized", "destroyed"][..]),
        ("testnet_genesis", &["created", "reset", "destroyed"][..]),
    ] {
        for step in steps {
            let mut row = json!({"chain":chain,"step":step});
            for arm in ["original", "cellscript"] {
                let record = &report[arm][chain][step];
                let tx = packed_tx(&record["tx"])?;
                let payload: usize = tx.witnesses().into_iter().map(|w| w.raw_data().len()).sum();
                row[arm] = json!({
                    "cycles":u64_hex(&record["cycles"])?,
                    "tx_bytes":tx.as_slice().len(),
                    "cell_deps":tx.raw().cell_deps().len(),
                    "witness_bytes":tx.witnesses().as_slice().len(),
                    "payload_bytes":payload,
                });
            }
            for key in ["witness_bytes", "payload_bytes"] {
                ensure!(row["original"][key] == row["cellscript"][key]);
            }
            let proof = u64::from(matches!(*step, "created" | "updated" | "reorganized"));
            for (key, width) in [("cell_deps", 1), ("tx_bytes", 37)] {
                ensure!(row["cellscript"][key] == row["original"][key].as_u64().context("cost")? + proof * width);
            }
            rows.push(row);
        }
    }
    Ok(Value::Array(rows))
}

#[test]
#[ignore = "requires an independent CKB integration run"]
fn fresh() -> Result<()> {
    let file = Path::new(&std::env::var("RUN_DIR")?).join("signed.json");
    let actual: Value = serde_json::from_slice(&fs::read(file)?)?;
    ensure!(actual["binary_sha256"] == sha256_hex(&fs::read(std::env::var("CKB_BIN")?)?));
    verify(&actual)?;
    signed_costs(&actual)?;
    Ok(())
}

fn verify(report: &Value) -> Result<()> {
    identity(report)?;
    let mut seen = BTreeSet::new();
    let lock = &report["original"]["deployment"]["tx"]["outputs"][0]["lock"];
    for mixed in [false, true] {
        let arm = &report[if mixed { "cellscript" } else { "original" }];
        let code = files(mixed).into_iter().map(|f| fs::read(root().join(f))).collect::<std::io::Result<Vec<_>>>()?;
        ensure!(arm["sha256"] == json!(code.iter().map(|b| sha256_hex(b)).collect::<Vec<_>>()));
        ensure!(ckb_hash_hex(code.last().context("verifier")?) == if mixed { PROOF_HASH } else { RUST_HASH });
        let hash = ckb_hash_hex(&code[0]);
        let deploy = &arm["deployment"];
        let mut tx = deploy["tx"].clone();
        let n = if mixed { 5 } else { 4 };
        ensure!(tx["outputs"].as_array().context("outputs")?.len() == n && tx["cell_deps"] == json!([always_success_dep(BASE)]));
        ensure!(tx["witnesses"].as_array().context("funding")?.iter().all(|v| v == "0x"));
        for (i, elf) in code.iter().enumerate() {
            let slot = 3 * i;
            ensure!(tx["outputs"][slot] == output((elf.len() as u64 + 100) * SHANNONS, lock));
            ensure!(tx["outputs_data"][slot].is_null());
            tx["outputs_data"][slot] = json!(hex0x(elf));
        }
        for slot in [1, 2] {
            ensure!(tx["outputs"][slot] == output(4 * AMOUNT, lock) && tx["outputs_data"][slot] == "0x");
        }
        let change = u64_hex(&tx["outputs"][n - 1]["capacity"])?;
        ensure!(change >= AMOUNT && tx["outputs"][n - 1] == output(change, lock) && tx["outputs_data"][n - 1] == "0x");
        committed(deploy, &tx, &mut seen)?;
        let deployed = committed_transaction_hash(deploy)?;
        for (name, c) in [("mainnet_headers", Chain::mainnet()), ("testnet_genesis", Chain::testnet())] {
            let main = c.flags == 0;
            let path = &arm[name];
            let created = &path["created"];
            let ty = type_for(&packed_tx(&created["tx"])?.raw().inputs().get(0).context("first input")?, &hash, c.flags);
            let cell = typed(lock, &ty);
            let mut check =
                |label: &str, inputs: &[(&Value, u64)], data: Vec<Vec<u8>>, proof: Option<Vec<u8>>, tip: Option<u64>| -> Result<()> {
                    let record = &path[label];
                    let tx = &record["tx"];
                    committed(record, tx, &mut seen)?;
                    for (i, (from, slot)) in inputs.iter().enumerate() {
                        link(tx, i, from, *slot)?;
                    }
                    ensure!(tx["inputs"].as_array().context("inputs")?.len() == inputs.len());
                    let mut deps = vec![dep(deployed, 0)];
                    if let Some(slot) = tip {
                        deps.push(dep(committed_transaction_hash(created)?, slot));
                    }
                    if mixed && proof.is_some() {
                        deps.push(dep(deployed, 3));
                    }
                    deps.push(group());
                    ensure!(tx["cell_deps"] == json!(deps) && tx["header_deps"] == json!([]) && tx["version"] == "0x0");
                    let outputs = if label == "destroyed" { vec![output(4 * AMOUNT, lock)] } else { vec![cell.clone(); data.len()] };
                    ensure!(tx["outputs"] == json!(outputs));
                    ensure!(tx["outputs_data"] == json!(data.iter().map(|v| hex0x(v)).collect::<Vec<_>>()));
                    signature(tx, lock, inputs.len(), proof.as_deref())
                };
            check("created", &[(deploy, if main { 1 } else { 2 })], c.initial(), Some(c.bootstrap()), None)?;
            if main {
                check("updated", &[(created, 0), (created, 2)], vec![vec![1], c.client(1, 1)], Some(c.update(1)), Some(1))?;
                let u = &path["updated"];
                check(
                    "reorganized",
                    &[(u, 0), (u, 1), (created, 1)],
                    vec![vec![0], c.client(0, 2), c.client(1, 2)],
                    Some(c.update(2)),
                    Some(3),
                )?;
                let r = &path["reorganized"];
                check("destroyed", &[(r, 0), (r, 1), (r, 2), (created, 3)], vec![vec![]], None, None)?;
            } else {
                let mut data = c.initial();
                data[0][0] = 1;
                check("reset", &[(created, 0), (created, 1), (created, 2), (created, 3)], data, None, None)?;
                let r = &path["reset"];
                check("destroyed", &[(r, 0), (r, 1), (r, 2), (r, 3)], vec![vec![]], None, None)?;
            }
            let checks = &path["checks"];
            ensure!(checks.as_object().context("checks")?.len() == (if main { 16 } else { 9 }) + usize::from(mixed));
            let create = "Outputs[0].Type";
            let spend = "Inputs[0].Type";
            for (label, code) in [("id", 35), ("info", 37), ("client", 40), ("height", 105), ("pow", 106)] {
                rejected(&checks[label], create, &hash, code)?;
            }
            if mixed {
                rejected(&checks["delegate"], create, &hash, 5)?;
            }
            rejected(&checks["partial"], spend, &hash, 47)?;
            for label in ["unsigned_create", "unsigned_destroy"] {
                rejected(&checks[label], "Inputs[0].Lock", SECP, -2)?;
            }
            if main {
                for label in ["unsigned_reorg", "unsigned_update"] {
                    rejected(&checks[label], "Inputs[0].Lock", SECP, -2)?;
                }
                for (label, code) in
                    [("reset", 16), ("missing_tip", 55), ("discontinuous", 106), ("mmr", 114), ("work", 64), ("fork", 79)]
                {
                    rejected(&checks[label], spend, &hash, code)?;
                }
            } else {
                rejected(&checks["unsigned_reset"], "Inputs[0].Lock", SECP, -2)?;
            }
        }
    }
    ensure!(seen.len() == 16);
    Ok(())
}
#[test]
fn changed_evidence_fails() -> Result<()> {
    let report: Value = serde_json::from_slice(&fs::read(root().join("docs/signed.json"))?)?;
    for (field, replacement) in [
        ("/original/mainnet_headers/created/tx/witnesses/0", json!("0x")),
        ("/original/testnet_genesis/checks/client/expected/error_code", json!(5)),
        ("/cellscript/deployment/tx/outputs_data/3", json!("0x")),
        ("/cellscript/mainnet_headers/reorganized/tx/cell_deps/1/out_point/index", json!("0x1")),
        ("/cellscript/mainnet_headers/updated/tx/outputs_data/0", json!("0x02")),
        ("/cellscript/testnet_genesis/reset/tx/witnesses/1", json!("0x11")),
        ("/cellscript/testnet_genesis/destroyed/status/status", json!("pending")),
    ] {
        let mut changed = report.clone();
        *changed.pointer_mut(field).context("fixture field")? = replacement;
        ensure!(verify(&changed).is_err(), "{field}");
    }
    Ok(())
}
