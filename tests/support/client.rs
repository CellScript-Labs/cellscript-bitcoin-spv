use super::*;
use ckb_testtool::{ckb_hash::blake2b_256, ckb_types::core::ScriptHashType};
use vectors::Chain;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
enum Case {
    Bootstrap,
    Shifted,
    Interleaved,
    BadId,
    BadTip,
    BadWidth,
    BadClientId,
    BadHash,
    BadHeight,
    BadPow,
    MissingProof,
    Advance,
    Reversed,
    NoTip,
    WrongNext,
    BadHeader,
    BadPeak,
    Reorganize,
    EqualWork,
    NoFork,
    Testnet,
    Reset,
    MainnetReset,
    Destroy,
    Partial,
    NoVerifier,
}

fn run(elf: &[u8], delegate: Option<&[u8]>, case: Case, accepted: bool) -> Value {
    use self::Case::*;
    let c = if matches!(case, Testnet | Reset) { Chain::testnet() } else { Chain::mainnet() };
    let mut ctx = Context::new_with_deterministic_rng();
    let helper = ctx.deploy_cell(ALWAYS_SUCCESS.clone());
    let code = ctx.deploy_cell(Bytes::copy_from_slice(elf));
    let lock = ctx.build_script(&helper, Bytes::new()).unwrap();
    let prev = |i: u32| packed::OutPoint::new_builder().tx_hash([0x92u8; 32].pack()).index(i).build();
    let first = packed::CellInput::new_builder().previous_output(prev(0)).build();
    let mut args = blake2b_256([first.as_slice(), &4u64.to_le_bytes()].concat()).to_vec();
    if case == BadId {
        args[0] ^= 1;
    }
    args.extend([3, c.flags]);
    let ty = ctx.build_script_with_hash_type(&code, ScriptHashType::Data2, args.into()).unwrap();
    let cell = |typed: bool, units: u64| {
        packed::CellOutput::new_builder()
            .lock(lock.clone())
            .type_(typed.then(|| ty.clone()).pack())
            .capacity(100_000_000_000 * units)
            .build()
    };
    let mut inputs = vec![];
    let mut outputs = c.initial();
    let mut tip = None;
    let mut proof = None;
    let mut at = 0;
    let mut needs_verifier = true;
    match case {
        Advance | Reversed | NoTip | WrongNext | BadHeader | BadPeak => {
            inputs = vec![vec![0], c.client(1, 0)];
            outputs = vec![vec![1], c.client(1, 1)];
            if case == Reversed {
                inputs.reverse();
                outputs.reverse();
                at = 1;
            }
            if case == WrongNext {
                inputs[1][0] = 2;
            }
            if case != NoTip {
                tip = Some(c.client(0, 0));
            }
            let mut extension = c.update(1);
            if case == BadHeader {
                extension[20] ^= 1;
            }
            if case == BadPeak {
                *extension.last_mut().unwrap() ^= 1;
            }
            proof = Some(extension);
        }
        Reorganize | EqualWork | NoFork => {
            inputs = vec![vec![1], c.client(1, 1), c.client(0, 0)];
            let height = if case == EqualWork { 1 } else { 2 };
            outputs = vec![vec![0], c.client(0, height), c.client(1, height)];
            if case != NoFork {
                tip = Some(c.client(2, 0));
            }
            proof = Some(c.update(height));
        }
        Reset | MainnetReset | Destroy | Partial => {
            needs_verifier = false;
            inputs = c.initial();
            if matches!(case, Destroy | Partial) {
                outputs.clear();
            } else {
                outputs[0][0] = 1;
            }
            if case == Partial {
                inputs.pop();
            }
        }
        _ => {
            let mut b = c.bootstrap();
            match case {
                Shifted => at = 1,
                BadTip => outputs[0][0] = 1,
                BadWidth => {
                    outputs[2].pop();
                }
                BadClientId => outputs[2][0] = 2,
                BadHash => outputs[2][1] ^= 1,
                BadHeight => b[0] ^= 1,
                BadPow => b[83] ^= 1,
                _ => {}
            }
            if case != MissingProof {
                proof = Some(b);
            }
        }
    }
    let mut deps = vec![code];
    if let Some(data) = tip {
        deps.push(ctx.create_cell(cell(true, 1), data.into()));
    }
    if let Some(d) = delegate.filter(|_| needs_verifier && case != NoVerifier) {
        deps.push(ctx.deploy_cell(Bytes::copy_from_slice(d)));
    }
    deps.push(helper);
    let mut tx = TransactionBuilder::default();
    for out in deps {
        tx = tx.cell_dep(packed::CellDep::new_builder().out_point(out).build());
    }
    let extra = matches!(case, Shifted | Interleaved);
    for i in 0..inputs.len().max(1) {
        let units = if inputs.is_empty() { 4 + u64::from(extra) } else { 1 };
        let data = inputs.get(i).cloned().unwrap_or_default();
        ctx.create_cell_with_out_point(prev(i as u32), cell(!inputs.is_empty(), units), data.into());
        tx = tx.input(packed::CellInput::new_builder().previous_output(prev(i as u32)).build());
    }
    if outputs.is_empty() {
        tx = tx.output(cell(false, inputs.len() as u64)).output_data(Bytes::new().pack());
    }
    for (i, data) in outputs.iter().enumerate() {
        if (case == Shifted && i == 0) || (case == Interleaved && i == 2) {
            tx = tx.output(cell(false, 1)).output_data(Bytes::new().pack());
        }
        tx = tx.output(cell(true, 1)).output_data(Bytes::copy_from_slice(data).pack());
    }
    let witness = packed::WitnessArgs::new_builder().output_type(proof.map(Bytes::from).pack()).build();
    for i in 0..inputs.len().max(at + 1) {
        tx = tx.witness(if i == at { witness.as_bytes() } else { Bytes::new() }.pack());
    }
    let tx = tx.build();
    let limit = 100_000_000;
    let verdict = ctx.verify_tx(&tx, limit);
    assert_eq!(verdict.is_ok(), accepted, "{case:?} full tx {verdict:?}");
    let trace = cost_trace::measure(&ctx, &tx, &ty, ScriptGroupType::Type, limit);
    assert_eq!(trace.status, "measured", "{:?}", trace.unavailable_reason);
    assert_eq!(trace.exit_code == Some(0), accepted, "{case:?}");
    let executed = delegate.is_some() && needs_verifier && !matches!(case, Interleaved | BadTip | BadWidth | BadClientId | NoVerifier);
    assert_eq!(trace.vms.len(), 1 + usize::from(executed), "{case:?}");
    let mut generations = vec![];
    for (i, vm) in trace.vms.iter().enumerate() {
        let program = if i == 0 { elf } else { delegate.unwrap() };
        assert_eq!(vm.program_sha256, hex::encode(Sha256::digest(program)));
        assert_eq!(vm.generation, i as u64);
        generations.push(json!({"sha256":vm.program_sha256,"elf_bytes":program.len(),
            "code_cell_shannons":(program.len() as u64+61)*100_000_000,"stack_bytes":vm.observed_stack_bytes,
            "touched_bytes":vm.touched_guest_page_bytes}));
    }
    json!({"exit":trace.exit_code,"group_cycles":trace.authoritative_cycles,"generations":generations,
        "witnesses_sha256":hex::encode(Sha256::digest(tx.data().witnesses().as_slice())),
        "script_hash":hex::encode(ty.calc_script_hash().as_slice()),"tx_bytes":tx.data().as_slice().len()})
}

#[test]
fn client_pairs() {
    use self::Case::*;
    let compiled = cellscript::compile_path_with_executable_surface_policy(
        "client",
        cellscript::CompileOptions { target: Some("riscv64-elf".into()), target_profile: Some("ckb".into()), ..Default::default() },
        Some(cellscript::CompileEntryScope::Action("verify".into())),
        cellscript::ExecutableSurfacePolicy::DenyFailClosed,
    )
    .unwrap();
    compiled.validate().unwrap();
    let translated = cellscript::strip_vm_abi_trailer(&compiled.artifact_bytes);
    let original = std::fs::read("target/upstream.elf").unwrap();
    let runtime = serde_json::to_value(&compiled.metadata.runtime).unwrap();
    let verifier = &runtime["trusted_external_verifiers"][0];
    assert_eq!(verifier["code_hash"], hex::encode(blake2b_256(&original)));
    assert_eq!(verifier["compiler_proves_internal_semantics"], false);
    let mut rows = vec![];
    for (case, exit) in [
        (Bootstrap, 0),
        (Shifted, 0),
        (Interleaved, 33),
        (BadId, 35),
        (BadTip, 37),
        (BadWidth, 39),
        (BadClientId, 40),
        (BadHash, 40),
        (BadHeight, 105),
        (BadPow, 106),
        (MissingProof, 38),
        (Advance, 0),
        (Reversed, 0),
        (NoTip, 55),
        (WrongNext, 50),
        (BadHeader, 106),
        (BadPeak, 114),
        (Reorganize, 0),
        (EqualWork, 64),
        (NoFork, 79),
        (Testnet, 0),
        (Reset, 0),
        (MainnetReset, 16),
        (Destroy, 0),
        (Partial, 47),
    ] {
        let a = run(&original, None, case, exit == 0);
        assert_eq!(a["exit"], exit, "{case:?}");
        let b = run(translated, Some(&original), case, exit == 0);
        assert_eq!(a["witnesses_sha256"], b["witnesses_sha256"]);
        let native = matches!(case, Reset | MainnetReset | Destroy | Partial);
        assert_eq!(a["tx_bytes"].as_u64().unwrap() + if native { 0 } else { 37 }, b["tx_bytes"]);
        let expected = if b["generations"].as_array().unwrap().len() == 1 && exit != 0 { 5 } else { exit };
        assert_eq!(b["exit"], expected, "{case:?}");
        rows.push(json!({"case":case,"upstream":a,"cellscript":b}));
    }
    let missing = run(translated, Some(&original), NoVerifier, false);
    assert_eq!(missing["exit"], 5);
    std::fs::write("target/client.json", serde_json::to_string_pretty(&rows).unwrap() + "\n").unwrap();
    let saved = std::fs::read_to_string("docs/client.json").unwrap();
    assert_eq!(serde_json::from_str::<Value>(&saved).unwrap(), json!(rows));
}
