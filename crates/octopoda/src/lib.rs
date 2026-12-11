// SPDX-FileCopyrightText: 2026 Iskaa303
// SPDX-License-Identifier: OSL-3.0

#![doc = include_str!("../README.md")]
#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(docsrs, feature(doc_cfg))]

pub use octopoda_core as core;
pub use octopoda_nn as nn;

#[cfg(feature = "sim")]
#[cfg_attr(docsrs, doc(cfg(feature = "sim")))]
pub use octopoda_sim as sim;
