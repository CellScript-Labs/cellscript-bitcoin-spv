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
    IdBeforeTip,
    IdBeforeWidth,
    MissingBeforeWidth,
    PowBeforeWidth,
    ClientBeforeWidth,
    BothInputInfo,
    NeitherInputInfo,
    InputClientWidth,
    BothOutputInfo,
    NeitherOutputInfo,
    OutputClientWidth,
    OutputInfo,
    OutputBeforeDep,
    DuplicateTip,
    TipWidth,
    TipId,
    NoUpdate,
    AdvanceWrap,
    BadInput,
    MissingInputInfo,
    DuplicateInputInfo,
    TipAbsent,
    DuplicateIds,
    WrongRing,
    BadOutput,
    MissingOutputInfo,
    DuplicateOutputInfo,
    WrongTip,
    TipNotWritten,
    WrongOutputIds,
    DifferentBodies,
    DuplicateFork,
    ForkWidth,
    ForkId,
    WorkBeforeFork,
    HighWorkInput,
    HighWorkOutput,
    RingWrap,
    HighIds,
    ReverseReorg,
    NoReorgProof,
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
    if matches!(case, BadId | IdBeforeTip | IdBeforeWidth) {
        args[0] ^= 1;
    }
    args.extend([if case == HighIds { 255 } else { 3 }, c.flags]);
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
        Advance | Reversed | NoTip | WrongNext | BadHeader | BadPeak | BothInputInfo | NeitherInputInfo | InputClientWidth
        | BothOutputInfo | NeitherOutputInfo | OutputClientWidth | OutputInfo | OutputBeforeDep | DuplicateTip | TipWidth | TipId
        | NoUpdate | AdvanceWrap => {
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
            match case {
                BothInputInfo => inputs[1] = vec![1],
                NeitherInputInfo => inputs[0] = c.client(0, 0),
                InputClientWidth => {
                    inputs[1].pop();
                }
                BothOutputInfo => outputs[1] = vec![1],
                NeitherOutputInfo => outputs[0] = c.client(0, 0),
                OutputClientWidth => {
                    outputs[1].pop();
                }
                OutputInfo | OutputBeforeDep => {
                    outputs[0][0] = 2;
                    if case == OutputBeforeDep {
                        tip = None;
                    }
                }
                TipWidth => {
                    tip.as_mut().unwrap().pop();
                }
                TipId => tip.as_mut().unwrap()[0] = 2,
                NoUpdate => proof = None,
                AdvanceWrap => {
                    inputs = vec![vec![2], c.client(0, 0)];
                    outputs = vec![vec![0], c.client(0, 1)];
                    tip = Some(c.client(2, 0));
                }
                _ => {}
            }
        }
        Reorganize | EqualWork | NoFork | BadInput | MissingInputInfo | DuplicateInputInfo | TipAbsent | DuplicateIds | WrongRing
        | BadOutput | MissingOutputInfo | DuplicateOutputInfo | WrongTip | TipNotWritten | WrongOutputIds | DifferentBodies
        | DuplicateFork | ForkWidth | ForkId | WorkBeforeFork | HighWorkInput | HighWorkOutput | RingWrap | HighIds | ReverseReorg
        | NoReorgProof => {
            inputs = vec![vec![1], c.client(1, 1), c.client(0, 0)];
            let height = if matches!(case, EqualWork | WorkBeforeFork | HighWorkOutput) { 1 } else { 2 };
            outputs = vec![vec![0], c.client(0, height), c.client(1, height)];
            if case != NoFork {
                tip = Some(c.client(2, 0));
            }
            proof = Some(c.update(height));
            match case {
                BadInput => {
                    inputs[1].pop();
                }
                MissingInputInfo => inputs[0] = c.client(2, 0),
                DuplicateInputInfo => inputs[2] = vec![0],
                TipAbsent => inputs[0][0] = 2,
                DuplicateIds => inputs[2][0] = 1,
                WrongRing => inputs[2][0] = 2,
                BadOutput => {
                    outputs[2].pop();
                }
                MissingOutputInfo => outputs[0] = outputs[2].clone(),
                DuplicateOutputInfo => outputs[1] = vec![0],
                WrongTip => outputs[0][0] = 1,
                TipNotWritten => outputs[1][0] = 1,
                WrongOutputIds => outputs[2][0] = 2,
                DifferentBodies => outputs[2][112] ^= 1,
                ForkWidth => {
                    tip.as_mut().unwrap().pop();
                }
                ForkId => tip.as_mut().unwrap()[0] = 1,
                WorkBeforeFork => tip = None,
                HighWorkInput => inputs[1][72] = 1,
                HighWorkOutput => {
                    outputs[1][72] = 1;
                    outputs[2][72] = 1;
                    tip = None;
                }
                RingWrap => {
                    inputs = vec![vec![0], c.client(0, 1), c.client(2, 0)];
                    outputs = vec![vec![2], c.client(2, height), c.client(0, height)];
                    tip = Some(c.client(1, 0));
                }
                HighIds => {
                    inputs = vec![vec![192], c.client(192, 1), c.client(191, 0)];
                    outputs = vec![vec![191], c.client(191, height), c.client(192, height)];
                    tip = Some(c.client(190, 0));
                }
                ReverseReorg => {
                    inputs.reverse();
                    outputs.reverse();
                    at = 2;
                }
                NoReorgProof => proof = None,
                _ => {}
            }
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
                BadTip | IdBeforeTip => outputs[0][0] = 1,
                IdBeforeWidth | MissingBeforeWidth | PowBeforeWidth | ClientBeforeWidth => {
                    outputs[2].pop();
                    if case == PowBeforeWidth {
                        b[83] ^= 1;
                    }
                    if case == ClientBeforeWidth {
                        outputs[1][1] ^= 1;
                    }
                }
                BadWidth => {
                    outputs[2].pop();
                }
                BadClientId => outputs[2][0] = 2,
                BadHash => outputs[2][1] ^= 1,
                BadHeight => b[0] ^= 1,
                BadPow => b[83] ^= 1,
                _ => {}
            }
            if !matches!(case, MissingProof | MissingBeforeWidth) {
                proof = Some(b);
            }
        }
    }
    let mut deps = vec![code];
    if let Some(data) = tip {
        if matches!(case, DuplicateTip | DuplicateFork) {
            deps.push(ctx.create_cell(cell(true, 1), data.clone().into()));
        }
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
    let executed = delegate.is_some()
        && matches!(
            case,
            Bootstrap
                | Shifted
                | BadWidth
                | BadClientId
                | BadHash
                | BadHeight
                | BadPow
                | MissingProof
                | Advance
                | Reversed
                | BadHeader
                | BadPeak
                | Reorganize
                | Testnet
                | MissingBeforeWidth
                | PowBeforeWidth
                | ClientBeforeWidth
                | NoUpdate
                | AdvanceWrap
                | RingWrap
                | HighIds
                | ReverseReorg
                | NoReorgProof
        );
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
    let profile = json!({
        "tx_cycles":verdict.ok(), "witness_bytes":tx.witnesses().as_slice().len(),
        "payload_bytes":tx.witnesses().into_iter().map(|w| w.raw_data().len()).sum::<usize>(),
        "instructions":trace.vms.iter().flat_map(|v|v.instructions.values()).sum::<u64>(),
        "ecalls":trace.vms.iter().flat_map(|v|v.syscalls.values()).sum::<u64>()
    });
    json!({"profile":profile,"exit":trace.exit_code,"group_cycles":trace.authoritative_cycles,"generations":generations,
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
    let guest = std::fs::read("target/artifacts/proofs.elf").unwrap();
    let verifier = &runtime["trusted_external_verifiers"][0];
    assert_eq!(verifier["code_hash"], hex::encode(blake2b_256(&guest)));
    assert_eq!(verifier["compiler_proves_internal_semantics"], false);
    let mut rows = vec![];
    let mut state = vec![];
    let mut profiles = vec![];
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
        (IdBeforeTip, 35),
        (IdBeforeWidth, 35),
        (MissingBeforeWidth, 38),
        (PowBeforeWidth, 106),
        (ClientBeforeWidth, 40),
        (BothInputInfo, 49),
        (NeitherInputInfo, 48),
        (InputClientWidth, 49),
        (BothOutputInfo, 52),
        (NeitherOutputInfo, 51),
        (OutputClientWidth, 52),
        (OutputInfo, 53),
        (OutputBeforeDep, 53),
        (DuplicateTip, 54),
        (TipWidth, 56),
        (TipId, 57),
        (NoUpdate, 58),
        (AdvanceWrap, 0),
        (BadInput, 65),
        (MissingInputInfo, 66),
        (DuplicateInputInfo, 68),
        (TipAbsent, 69),
        (DuplicateIds, 71),
        (WrongRing, 71),
        (BadOutput, 72),
        (MissingOutputInfo, 73),
        (DuplicateOutputInfo, 74),
        (WrongTip, 53),
        (TipNotWritten, 75),
        (WrongOutputIds, 76),
        (DifferentBodies, 77),
        (DuplicateFork, 78),
        (ForkWidth, 80),
        (ForkId, 81),
        (WorkBeforeFork, 64),
        (HighWorkInput, 64),
        (HighWorkOutput, 79),
        (RingWrap, 0),
        (HighIds, 0),
        (ReverseReorg, 0),
        (NoReorgProof, 58),
    ] {
        eprintln!("{case:?}");
        let mut a = run(&original, None, case, exit == 0);
        assert_eq!(a["exit"], exit, "{case:?}");
        let mut b = run(translated, Some(&guest), case, exit == 0);
        assert_eq!(a["witnesses_sha256"], b["witnesses_sha256"]);
        let native = matches!(case, Reset | MainnetReset | Destroy | Partial);
        assert_eq!(a["tx_bytes"].as_u64().unwrap() + if native { 0 } else { 37 }, b["tx_bytes"]);
        assert_eq!(b["exit"], exit, "{case:?}");
        let extras = |row: &mut Value| row.as_object_mut().unwrap().remove("profile").unwrap();
        let pa = extras(&mut a);
        let pb = extras(&mut b);
        for key in ["witness_bytes", "payload_bytes"] {
            assert_eq!(pa[key], pb[key]);
        }
        profiles.push(json!({"case":case,"upstream":pa,"cellscript":pb}));
        let target = if rows.len() < 25 { &mut rows } else { &mut state };
        target.push(json!({"case":case,"upstream":a,"cellscript":b}));
    }
    let missing = run(translated, Some(&guest), NoVerifier, false);
    assert_eq!(missing["exit"], 5);
    std::fs::write("target/client.json", serde_json::to_string_pretty(&rows).unwrap() + "\n").unwrap();
    assert_eq!((rows.len(), state.len(), profiles.len()), (25, 41, 66));
    for (name, values) in [("state", state), ("profiles", profiles)] {
        std::fs::write(format!("target/{name}.json"), serde_json::to_string_pretty(&values).unwrap() + "\n").unwrap();
        let saved = std::fs::read_to_string(format!("docs/{name}.json")).unwrap();
        assert_eq!(json!(values), serde_json::from_str::<Value>(&saved).unwrap());
    }
    let saved = std::fs::read_to_string("docs/client.json").unwrap();
    assert_eq!(serde_json::from_str::<Value>(&saved).unwrap(), json!(rows));
}
