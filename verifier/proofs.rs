// SPDX-License-Identifier: MIT
//! Bitcoin bootstrap and MMR proof verification after the CellScript parent
//! has bound the group, current client, successor IDs and fork dependency.
//! This program is an EXEC target and cannot validate the Type by itself.
#![no_std]
#![no_main]

use ckb_bitcoin_spv_verifier::types::{
    core::SpvClient,
    packed::{SpvBootstrapReader, SpvClientReader, SpvUpdateReader},
    prelude::*,
};
use ckb_std::{ckb_constants::Source, default_alloc, error::SysError, high_level as hl};
use error::{InternalError as Failure, Result};

#[allow(dead_code)]
#[path = "../.deps/bitcoin-spv/contracts/ckb-bitcoin-spv-type-lock/src/error.rs"]
mod error;

ckb_std::entry!(program_entry);
default_alloc!();

fn program_entry() -> i8 {
    match verify() {
        Ok(()) => 0,
        Err(err) => err.into(),
    }
}

fn bootstrap(info: usize) -> Result<()> {
    let witness = hl::load_witness_args(info, Source::Output)?;
    let field = witness.output_type().to_opt().ok_or(Failure::CreateWitnessIsNotExisted)?;
    let bootstrap = SpvBootstrapReader::from_slice(&field.raw_data()).map_err(|_| SysError::Encoding)?.to_entity();
    let mut expected = bootstrap.initialize_spv_client()?;
    // Compare the complete initialized result in wire order. No client
    // bytes can take precedence over bootstrap decoding or header checks.
    for (index, data) in hl::QueryIter::new(hl::load_cell_data, Source::GroupOutput).skip(1).enumerate() {
        let actual = SpvClientReader::from_slice(&data).map_err(|_| Failure::CreateBadClientCellData)?;
        expected.id = u8::try_from(index).map_err(|_| SysError::Encoding)?;
        if actual.as_slice() != expected.pack().as_slice() {
            return Err(Failure::CreateNewClientIsIncorrect.into());
        }
    }
    Ok(())
}

fn verify() -> Result<()> {
    let own = hl::load_script_hash()?;
    let mut outputs = hl::QueryIter::new(hl::load_cell_type_hash, Source::Output)
        .enumerate()
        .filter_map(|(i, hash)| (hash == Some(own)).then_some(i));
    let first = outputs.next().ok_or(SysError::IndexOutOfBound)?;
    match hl::load_cell_type_hash(0, Source::GroupInput) {
        Err(SysError::IndexOutOfBound) => return bootstrap(first),
        Err(err) => return Err(err.into()),
        Ok(_) => {}
    }

    // Resolve the absolute output witness coordinate. The parent has
    // already proved exactly one info and one or more client outputs.
    let mut info = None;
    let mut client = None;
    for index in core::iter::once(first).chain(outputs) {
        let data = hl::load_cell_data(index, Source::Output)?;
        if data.len() == 1 {
            info = Some((index, data[0]));
        } else if client.is_none() {
            client = Some(data);
        }
        if client.is_some() && info.is_some() {
            break;
        }
    }
    let (index, id) = info.ok_or(Failure::UpdateOutputInfoNotFound)?;
    let raw = client.ok_or(Failure::UpdateOutputClientNotFound)?;
    let mut output: SpvClient = SpvClientReader::from_slice(&raw).map_err(|_| SysError::Encoding)?.unpack();
    // In a reorganization the parent proves all output bodies identical
    // except for their IDs. For an update retain the original output ID.
    match hl::load_cell_type_hash(2, Source::GroupInput) {
        Ok(Some(_)) => output.id = id,
        Err(SysError::IndexOutOfBound) => {}
        Err(err) => return Err(err.into()),
        Ok(None) => return Err(SysError::ItemMissing.into()),
    }
    let dep = hl::QueryIter::new(hl::load_cell_type_hash, Source::CellDep)
        .position(|hash| hash == Some(own))
        .ok_or(Failure::UpdateCellDepNotFound)?;
    let data = hl::load_cell_data(dep, Source::CellDep)?;
    let mut prior: SpvClient = SpvClientReader::from_slice(&data).map_err(|_| SysError::Encoding)?.unpack();
    prior.id = id;
    let witness = hl::load_witness_args(index, Source::Output)?;
    let field = witness.output_type().to_opt().ok_or(Failure::UpdateWitnessIsNotExisted)?;
    let update = SpvUpdateReader::from_slice(&field.raw_data()).map_err(|_| SysError::Encoding)?.to_entity();
    let args = hl::load_script()?.args().raw_data();
    let flags = *args.get(33).ok_or(SysError::Encoding)?;
    prior.pack().verify_new_client(&output.pack(), update, flags)?;
    Ok(())
}
