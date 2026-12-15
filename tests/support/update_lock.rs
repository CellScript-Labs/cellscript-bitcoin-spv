// SPDX-License-Identifier: MIT
use super::*;
use ckb_testtool::{ckb_hash::blake2b_256, ckb_types::core::ScriptHashType};

fn proof(payload: Option<&[u8]>) -> Bytes {
    packed::WitnessArgs::new_builder()
        .lock(payload.map(Bytes::copy_from_slice).pack())
        .input_type(Some(Bytes::from_static(b"state")).pack())
        .build()
        .as_bytes()
}

struct Case {
    name: &'static str,
    args: Vec<u8>,
    witnesses: Vec<Bytes>,
    input: [u64; 2],
    output: [u64; 2],
    as_type: bool,
    exit: i8,
}

fn execute(elf: &[u8], case: &Case) -> Value {
    let mut ctx = Context::new_with_deterministic_rng();
    let helper = ctx.deploy_cell(ALWAYS_SUCCESS.clone());
    let other = ctx.build_script_with_hash_type(&helper, ScriptHashType::Data2, Bytes::new()).unwrap();
    let op = ctx.deploy_cell(Bytes::copy_from_slice(elf));
    let lock = ctx.build_script_with_hash_type(&op, ScriptHashType::Data2, case.args.clone().into()).unwrap();
    let cell = |capacity: u64, lock: &packed::Script| packed::CellOutput::new_builder().capacity(capacity).lock(lock.clone()).build();
    let mut builder = TransactionBuilder::default();
    for input in [cell(case.input[0], &lock), cell(100_000_000_000, &other), cell(case.input[1], &lock)] {
        let point = ctx.create_cell(input, Bytes::new());
        builder = builder.input(packed::CellInput::new_builder().previous_output(point).build());
    }
    let unrelated = cell(30_000_000_000, &other).as_builder().type_(case.as_type.then_some(lock.clone()).pack()).build();
    for output in [cell(case.output[0], &lock), unrelated, cell(case.output[1], &lock)] {
        builder = builder.output(output).output_data(Bytes::new().pack());
    }
    for w in &case.witnesses {
        builder = builder.witness(w.pack());
    }
    let tx = ctx.complete_tx(builder.build());
    let row = observe(&ctx, &tx, &lock, ScriptGroupType::Lock, elf, case.exit == 0);
    assert_eq!(row["exit"], case.exit);
    row
}

#[test]
fn update_authority() {
    let rust = std::fs::read("target/update-lock.elf").unwrap();
    let elf = std::fs::read("target/artifacts/update_lock.elf").unwrap();
    let key = vec![9; 257];
    let good = proof(Some(&key));
    let bad = proof(Some(b"wrong"));
    let absent = proof(None);
    let cap = 20_000_000_000;
    let normal = |name, witnesses, exit| Case {
        name,
        witnesses,
        args: blake2b_256(&key).to_vec(),
        input: [cap, cap],
        output: [cap, cap - 1],
        as_type: false,
        exit,
    };
    let mut invalid = bad.to_vec();
    *invalid.get_mut(12).unwrap() = 0;
    let cases = [
        Case { output: [cap, cap], ..normal("preserve without proof", vec![], 0) },
        Case { output: [cap, cap + 1], ..normal("increase without proof", vec![], 0) },
        normal("unrelated capacity is excluded", vec![], 20),
        normal("absent field", vec![absent.clone()], 20),
        normal("unrelated witness", vec![absent.clone(), good.clone()], 20),
        normal("late matching proof", vec![absent.clone(), bad.clone(), good.clone()], 0),
        normal("repeated proof", vec![good.clone(), bad.clone(), good.clone()], 0),
        normal("late mismatch after match", vec![good.clone(), absent.clone(), bad.clone()], 17),
        normal("wrong proof", vec![bad.clone()], 17),
        normal("malformed witness ignored", vec![invalid.into()], 20),
        normal("present empty proof", vec![proof(Some(&[]))], 17),
        Case { args: blake2b_256([]).to_vec(), ..normal("empty digest", vec![proof(Some(&[]))], 0) },
        Case { args: vec![], ..normal("short arguments", vec![good.clone()], 17) },
        Case { output: [cap, cap], ..normal("bad proof even when conserving", vec![bad.clone()], 17) },
        Case { input: [u64::MAX, cap], ..normal("input overflow", vec![], 18) },
        Case { output: [cap, u64::MAX], ..normal("output overflow", vec![], 19) },
        Case { as_type: true, ..normal("forbid Lock as output Type", vec![good], 16) },
        Case { as_type: true, ..normal("capacity before output Type", vec![], 20) },
    ];
    let mut rows = vec![];
    for case in cases {
        eprintln!("update case {}", case.name);
        let a = execute(&rust, &case);
        let b = execute(&elf, &case);
        assert_eq!(a["tx_bytes"], b["tx_bytes"]);
        rows.push(json!({"name":case.name, "upstream":a,"cellscript":b}));
    }
    std::fs::write("target/update-lock.json", serde_json::to_string_pretty(&rows).unwrap() + "\n").unwrap();
    assert_eq!(std::fs::read("target/update-lock.json").unwrap(), include_bytes!("../../docs/update-lock.json"));
}
