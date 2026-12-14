#![recursion_limit = "1024"]
//! The prover as a library: the gadgets, the composer that states one segment
//! over them, and the two device paths they are proved on.
//!
//! The binary is `cli`, and it is the only caller here that reads a command
//! line. Everything else is reachable on its own, which is what lets one gadget
//! be built, proved and priced without composing a segment around it -- the
//! `argmax`, `embed`, `requant` and `residual_stream` subcommands each do
//! exactly that.
//!
//! What the proof binds, edge by edge, is `docs/statement.md`; the recorded
//! digests are `prover/README.md`.

pub mod bf16;
pub mod boundary;
pub mod chunks;
pub mod cli;
pub mod common;
pub mod compose;
pub mod cudagen;
pub mod cudakernels;
pub mod devacc;
pub mod devfrac;
pub mod devlogup;
pub mod devpre;
pub mod devtab;
pub mod device;
pub mod device_witness;
pub mod encoding;
pub mod exprprobe;
pub mod gadgets;
pub mod gencudakernels;
pub mod gkr_key_tile;
pub mod gkrlink;
pub mod layer;
pub mod layout;
pub mod logup_run;
pub mod plogup;
pub mod precache;
pub mod relations;
pub mod scalars;
pub mod shaperoot;
pub mod spans;
pub mod util;
pub mod witread;

// The prover's own kernels' symbols, for a build without the `cuda` feature:
// each aborts if reached. See `stwo::cuda_abort_stubs`.
#[cfg(not(feature = "cuda"))]
mod nocuda_stubs {
    stwo::cuda_abort_stubs!(
        zk_acc_scan,
        zk_acc_last,
        zk_acc_stage2,
        zk_acc_tok,
        zk_flags_key_tile,
        zk_witness_gen_pre_table,
        zk_witness_gen_tables,
        zk_witness_gen_sel,
        zk_witness_gen_residual_stream,
        zk_witness_gen_key_tile_tok,
        zk_witness_gen_key_tile_grid,
        zk_witness_gen_key_tile_chan,
        zk_witness_gen_freivalds,
        zk_witness_gen_dequant,
        zk_witness_gen_attnout,
    );
}

/// The dequant gadget's device witness generation, under the name `devacc.rs`
/// still reaches it by. The file is `gadgets/dequant/device.rs` since #197.
pub use gadgets::dequant::device as dev_dequant_witness_gen;

/// The shared device witness-generation plumbing, under the name five callers
/// outside #197's owned files still reach it by. The file is `device_witness.rs`
/// since #197, and each family's generation is its own gadget's `device`.
pub use device_witness as dev_attention_freivalds_witness_gen;
