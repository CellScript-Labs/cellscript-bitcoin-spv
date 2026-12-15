// SPDX-License-Identifier: MIT
//! Preserve the Bitcoin proof contract, deployed artifact, original positions and wallet approvals.
use cellscript::{
    package::{
        Lockfile, PackageManager, ResolutionOptions,
        frozen_interface::{EntrySelection, compile_module, compile_ordinary_module},
    },
    protocol_bundle::{
        check_compiled_protocol_bundle_file, check_protocol_bundle_file,
        recipe::{Recipe, RecipeRole},
    },
};
use cellscript_ckb_adapter::{materialize_compiled_protocol_bundle_report, materialize_protocol_bundle_report};
use ckb_types::{packed, prelude::*};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{fs, path::Path, process::Command};

fn hash(bytes: &[u8]) -> String {
    format!("0x{}", hex::encode(cellscript::ckb_blake2b256(bytes)))
}
fn decode(x: &Value) -> Vec<u8> {
    hex::decode(x.as_str().unwrap().strip_prefix("0x").unwrap()).unwrap()
}
fn number(x: &Value) -> u64 {
    u64::from_str_radix(x.as_str().unwrap().strip_prefix("0x").unwrap(), 16).unwrap()
}
fn point(x: &Value) -> Value {
    json!({"index":number(&x["index"]),"tx_hash":x["tx_hash"]})
}
fn write(path: &Path, data: &Value) {
    fs::write(path, serde_json::to_string_pretty(data).unwrap() + "\n").unwrap()
}
fn freeze(path: &Path, network: &Value, package: &str) {
    fs::create_dir_all(path.join("src")).unwrap();
    fs::copy(format!("{package}/src/main.cell"), path.join("src/main.cell")).unwrap();
    let genesis = network["genesis_hash"].as_str().unwrap();
    let manifest = fs::read_to_string(format!("{package}/Cell.toml")).unwrap();
    fs::write(
        path.join("Cell.toml"),
        format!("{manifest}\n[environments.dev]\nchain_id = \"ckb_integration_test\"\ngenesis_hash = \"{genesis}\"\n"),
    )
    .unwrap();
    let mut manager = PackageManager::new(path);
    let manifest = manager.read_manifest().unwrap();
    let options = ResolutionOptions { environment: Some("dev".into()), offline: true, ..Default::default() };
    manager.resolve_dependencies_with_options(&options).unwrap();
    let mut lock = Lockfile::new();
    lock.package.source_hash = Some(cellscript::package::registry::compute_source_hash(path).unwrap());
    lock.merge_resolution(&manager, &manifest, &options).unwrap();
    lock.write_to_root(path).unwrap();
}

fn main() {
    let baseline: Value = serde_json::from_slice(&fs::read("docs/signed.json").unwrap()).unwrap();
    let fresh = std::env::args_os().nth(1);
    let saved = if let Some(path) = &fresh {
        let row: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        for key in ["revision", "genesis"] {
            assert_eq!(row[key], baseline[key]);
        }
        row
    } else {
        baseline
    };
    let network = json!({"chain_id":"ckb_integration_test","genesis_hash":saved["genesis"]});
    let work = Path::new(if fresh.is_some() { "target/fresh-review" } else { "target/mixed-review" });
    let items = compile(work, &network, &saved);
    let mut records = Vec::new();
    let ledger = &saved["cellscript"];
    for (group, steps) in [
        ("mainnet_headers", vec!["created", "updated", "reorganized", "destroyed"]),
        ("testnet_genesis", vec!["created", "reset", "destroyed"]),
    ] {
        for step in steps {
            let path = &ledger[group];
            records.push(review(work, ledger, path, &network, &items, &format!("{group}-{step}"), &path[step]));
        }
    }
    write(&work.join("evidence.json"), &json!(records));
}

fn compile(work: &Path, network: &Value, receipt: &Value) -> Vec<Value> {
    let package = "client";
    let saved = &receipt["cellscript"];
    let code = 0;
    let verifier = fs::read("target/artifacts/proofs.elf").unwrap();
    assert_eq!(format!("0x{}", hex::encode(Sha256::digest(&verifier))), saved["sha256"][1]);
    let pkg = work.join("package");
    freeze(&pkg, network, package);
    let path = pkg.canonicalize().unwrap();
    let root = camino::Utf8Path::from_path(&path).unwrap();
    let entry = EntrySelection::Action("verify".into());
    let module = compile_ordinary_module(root, "dev", Default::default(), entry.clone()).unwrap();
    let independent = compile_module(root, "dev", Default::default(), entry).unwrap();
    let [elf, metadata, record, map] = independent.bundle();
    assert_eq!(elf, fs::read(format!("target/artifacts/{package}.elf")).unwrap());

    assert_eq!(module.artifact(), elf);
    assert_eq!(format!("0x{}", hex::encode(Sha256::digest(elf))), saved["sha256"][code]);
    fs::write(work.join("program.elf"), elf).unwrap();
    fs::write(work.join("metadata.json"), metadata).unwrap();
    fs::write(work.join("record.json"), record).unwrap();
    fs::write(work.join("map.json"), map).unwrap();
    write(&work.join("ordinary.json"), &serde_json::to_value(module.metadata()).unwrap());
    let meta = serde_json::to_value(module.metadata()).unwrap();
    let expected = json!(["exec"]);
    assert_eq!(meta["actions"][0]["effects"]["process_ops"], expected);
    let verifiers = meta["runtime"]["trusted_external_verifiers"].as_array().unwrap();
    assert_eq!(verifiers.len(), 1);
    for v in verifiers {
        assert_eq!(v["compiler_proves_internal_semantics"], false);
        assert_eq!(format!("0x{}", v["code_hash"].as_str().unwrap()), hash(&verifier));
    }
    let strict = cellscript::proof_plan::soundness::check_metadata(module.metadata(), true);
    assert_eq!(strict.issue_count, 0, "{strict:?}");
    let mut descriptors = vec![];
    for (name, file) in [("developer", "ordinary.json"), ("architect", "metadata.json")] {
        let status = Command::new(std::env::var("SDK_CLI").unwrap())
            .current_dir(work)
            .args(["gen-builder", "--metadata", file, "--target", "typescript", "--output", &format!("{name}-sdk")])
            .status()
            .unwrap();
        assert!(status.success());
        let mut item = json!({"id":"program","package_coordinate":module.package_coordinate(),"lock_node_id":module.lock_node_identity(),
            "entry":{"kind":"action","name":"verify"},"script_role":"type",
            "files":{"artifact":"program.elf","metadata":file,"builder_manifest":format!("{name}-sdk/cellscript-builder-manifest.json")},
            "deployment":{"network":network,"artifact_hash":hex::encode(cellscript::ckb_blake2b256(elf)),"script":null,
            "code_cell_dep":{"out_point":{"tx_hash":null,"index":code},"dep_type":"code"}}});
        if name == "developer" {
            item["compiled_source"] = json!({"package":"package","environment":"dev"});
        } else {
            item["files"]["lowering_record"] = json!("record.json");
            item["files"]["source_map"] = json!("map.json");
        }
        descriptors.push(item);
    }
    descriptors
}

fn cell(tx: &Value, i: usize) -> Value {
    let out = &tx["outputs"][i];
    let data = &tx["outputs_data"][i];
    let packed: packed::CellOutput = serde_json::from_value::<ckb_jsonrpc_types::CellOutput>(out.clone()).unwrap().into();
    let commitment = hash(&[packed.as_slice(), &decode(data)].concat());
    json!({"cell_commitment":commitment,"capacity":number(&out["capacity"]),"lock":out["lock"],"type":out["type"],"data":data})
}

fn review(work: &Path, saved: &Value, stages: &Value, network: &Value, items: &[Value], stage: &str, receipt: &Value) -> Value {
    let tx = &receipt["tx"];
    let original: packed::Transaction = serde_json::from_value::<ckb_jsonrpc_types::Transaction>(tx.clone()).unwrap().into();
    let id = format!("0x{}", hex::encode(original.calc_tx_hash().as_slice()));
    let mut inputs = Vec::new();
    let mut members = vec![];
    let script = stages["created"]["tx"]["outputs"][0]["type"].clone();
    for i in 0..original.raw().inputs().len() {
        let prev = point(&tx["inputs"][i]["previous_output"]);
        let parent = std::iter::once(&saved["deployment"])
            .chain(stages.as_object().unwrap().values())
            .find(|p| p["tx_hash"] == prev["tx_hash"])
            .unwrap();
        assert_eq!(parent["status"]["status"], "committed");
        let j = prev["index"].as_u64().unwrap() as usize;
        let mut v = cell(&parent["tx"], j);
        v["out_point"] = prev;
        v["since"] = json!(number(&tx["inputs"][i]["since"]));
        if !v["type"].is_null() {
            assert_eq!(v["type"], script);
            members.push(("input", i));
        }
        inputs.push(v);
    }
    for i in 0..original.raw().outputs().len() {
        let ty = &tx["outputs"][i]["type"];
        if !ty.is_null() {
            assert_eq!(ty, &script);
            members.push(("output", i));
        }
    }
    assert_eq!(members[0], (if stage.ends_with("-created") { "output" } else { "input" }, 0));
    assert_eq!(receipt["status"]["status"], "committed");
    assert_eq!(receipt["tx_hash"], id);
    assert_eq!(script["code_hash"], hash(&fs::read(work.join("program.elf")).unwrap()));
    assert_eq!(script["hash_type"], "data2");
    let roles:Vec<_>=members.iter().map(|(loc,index)| json!({"name":format!("{loc}-{index}"),"artifact":"program","location":loc,"index":index,"ownership":"shared-read","expected_type":script})).collect();
    let (location, head) = members[0];
    let ins: Vec<_> = (0..inputs.len()).map(|i| format!("in{i}")).collect();
    let outputs: Vec<_> = (0..original.raw().outputs().len()).map(|i| cell(tx, i)).collect();
    let outs: Vec<_> = (0..outputs.len()).map(|i| format!("out{i}")).collect();
    let port = if location == "input" { &ins[head] } else { &outs[head] };
    let recipe = json!({"roots":[stage],"actions":{(stage):{"inputs":ins,"outputs":outs,"entry":{"entry":items[0]["entry"],"location":location,"port":port,"script_role":"type","script":script}}}});
    let plan = serde_json::from_value::<Recipe>(recipe.clone()).unwrap().plan().unwrap();
    let bind =
        |ports: &[String], cells: Vec<Value>| ports.iter().zip(cells).map(|(p, v)| (RecipeRole::new(stage, p.as_str()), v)).collect();
    let inputs = plan.bind_inputs(bind(&ins, inputs)).unwrap();
    let outputs = plan.bind_outputs(bind(&outs, outputs)).unwrap();
    let deps: Vec<_> = tx["cell_deps"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| json!({"out_point":point(&d["out_point"]),"dep_type":d["dep_type"]}))
        .collect();

    let deploy = &saved["deployment"]["tx_hash"];
    assert_eq!(deps[0]["out_point"], json!({"tx_hash":deploy,"index":0}));
    assert_eq!(deps.last().unwrap()["dep_type"], "dep_group");
    let mut claims = vec![];
    let mut slots = vec![];
    let mut sizes = vec![];
    assert_eq!(original.witnesses().len(), inputs.len());
    for (index, w) in original.witnesses().into_iter().enumerate() {
        let raw = w.raw_data();
        sizes.push(raw.len());
        let (layout, domain) = if index == 0 {
            let table = packed::WitnessArgs::from_slice(&raw).unwrap();
            assert_eq!(table.lock().to_opt().unwrap().raw_data().len(), 65);
            if table.output_type().is_some() {
                ("WitnessArgs(wallet,output_type)", "secp256k1-sighash-all")
            } else {
                ("WitnessArgs(wallet)", "secp256k1-sighash-all")
            }
        } else {
            assert!(raw.is_empty());
            ("empty", "secp256k1-sighash-all")
        };
        let abi = hash(layout.as_bytes());
        let digest = hash(&raw);
        slots.push(json!({"raw":{"bytes":tx["witnesses"][index],"schema_hash":abi,"commitment":digest}}));
        claims.push(json!({"name":format!("pack-{index}"),"artifact":"program","field":"raw","index":index,
            "ownership":"exclusive-write","abi":abi,"value_commitment":digest,"signing_domain":domain}));
    }
    let mut data = json!({"schema":"cellscript-protocol-bundle-input-v1","network":network,
        "transaction":{"version":0,"inputs":inputs,"outputs":outputs,"cell_deps":deps,"header_deps":[],"witnesses":slots,
        "fee_policy_hash":hash(b"no-fee"),"change_policy_hash":hash(b"exact-outputs")},"roles":roles,"witnesses":claims});
    for (mode, item) in ["developer", "architect"].into_iter().zip(items) {
        let mut bound = item.clone();
        bound["deployment"]["script"] = script.clone();
        bound["deployment"]["code_cell_dep"]["out_point"]["tx_hash"] = saved["deployment"]["tx_hash"].clone();
        data["artifacts"] = json!([bound]);
        write(&work.join(format!("{stage}-{mode}.json")), &data);
        for index in 0..ins.len() {
            let mut changed = data.clone();
            let raw = &mut changed["transaction"]["witnesses"][index]["raw"]["bytes"];
            *raw = json!(format!("{}00", raw.as_str().unwrap()));
            let probe = work.join("changed.json");
            write(&probe, &changed);
            let error = if mode == "developer" {
                check_compiled_protocol_bundle_file(&probe).err().unwrap()
            } else {
                check_protocol_bundle_file(&probe).err().unwrap()
            };
            assert!(error.message.contains(&format!("witness[{index}].raw_bytes does not match")), "{error:?}");
        }
    }
    let developer = check_compiled_protocol_bundle_file(&work.join(format!("{stage}-developer.json"))).unwrap();
    let architect = check_protocol_bundle_file(&work.join(format!("{stage}-architect.json"))).unwrap();
    assert_eq!(developer.status, "ok", "{:?}", developer.conflicts);
    assert_eq!(architect.status, "ok", "{:?}", architect.conflicts);
    plan.check_compiled_projection(&developer.bundle).unwrap();
    plan.check_bundle(&architect.bundle).unwrap();
    let dev = serde_json::to_vec(&developer).unwrap();
    let arch = serde_json::to_vec(&architect).unwrap();
    assert!(materialize_protocol_bundle_report(&dev).is_err());
    assert!(materialize_compiled_protocol_bundle_report(&dev, &architect.bundle_hash).is_err());
    let (a, da) = materialize_compiled_protocol_bundle_report(&dev, &developer.bundle_hash).unwrap();
    let (b, db) = materialize_protocol_bundle_report(&arch).unwrap();
    assert_eq!(a.data().as_slice(), original.as_slice());
    assert_eq!(b.data().as_slice(), original.as_slice());
    assert_eq!(da.fee_shannons, 0);
    assert_eq!(db.fee_shannons, 0);
    assert_eq!(da.raw_transaction_hash, id);
    assert_eq!(db.raw_transaction_hash, id);

    let mut wrong = recipe.clone();
    wrong["actions"][stage]["entry"]["script"]["code_hash"] = hash(b"another deployment").into();
    let incorrect = serde_json::from_value::<Recipe>(wrong).unwrap().plan().unwrap();
    assert!(incorrect.check_compiled_projection(&developer.bundle).is_err());
    assert!(incorrect.check_bundle(&architect.bundle).is_err());
    json!({"step":stage,"transaction":id,"bytes":original.as_slice().len(),"sha256":hex::encode(Sha256::digest(original.as_slice())),
        "recipe":recipe,"developer":da.artifact_assurance,"architect":db.artifact_assurance,"witness_bytes":sizes,
        "members":members,"stale_commitments_rejected_per_mode":slots.len(),"wrong_script_rejected":true,"compiler_artifacts":1})
}
