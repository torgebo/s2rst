// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 Torgeir Børresen <tb@starkad.no>

//! Original test for [`super::LatLngRectBounder`] (specs/017-region-covering-parity, F7). Written
//! for this crate, not ported from upstream S2.

use super::*;
use crate::s2::CellId;

/// Edges between the centres of two leaf cells, and the bits of the latitudes that C++ bounds them
/// with (google/s2geometry `37a4501`). With `hypot`, one of the two is off by one bit in each row.
#[rustfmt::skip]
const EDGES: [[u64; 4]; 8] = [
    [0x972a_4d58_bd07_d7eb, 0x9403_0cbe_f4de_9b0f, 0xbfda_1636_cf9a_3994, 0xbfd9_d6c3_c58b_43a1],
    [0x79b9_d139_3d28_eed9, 0x786e_6a2f_b43d_dbf5, 0x3fb6_4265_91dc_9aa7, 0x3fb6_5e33_be1c_d46d],
    [0x42f2_aa5e_33ed_935f, 0x5dc7_829a_c8ab_e5b9, 0x3feb_c066_b224_8fd8, 0x3fec_6e15_90b1_1e3f],
    [0x398e_02e6_a988_5159, 0x36a6_3b48_96c4_ce13, 0x3fdb_1a72_69e6_193f, 0x3fdc_afa3_ec66_e359],
    [0x2bdd_d519_817d_e229, 0x2bc6_d540_273b_a55f, 0xbfde_6502_8f9e_fad1, 0xbfde_6045_6f90_053e],
    [0x993b_26c9_e4fe_cba9, 0x99a4_6cfb_66c6_4147, 0xbfe0_d66f_2466_be37, 0xbfe0_c02c_b793_7516],
    [0x8b0c_b993_fb16_4497, 0x0bbf_9ca7_9f75_d059, 0x3fda_cfd9_9af4_1792, 0x3fdc_b33d_1890_b861],
    [0x4b66_8090_d6e5_5bb3, 0x4b72_c253_8c11_1a13, 0x3fea_5c58_2b4e_0ab5, 0x3fea_6a8c_2646_5a4b],
];

#[test]
fn latitude_bounds_have_upstreams_bits() {
    for [a, b, lo, hi] in EDGES {
        let mut bounder = LatLngRectBounder::new();
        bounder.add_point(CellId(a).to_point());
        bounder.add_point(CellId(b).to_point());
        let lat = bounder.get_bound().lat;
        assert_eq!(
            [lat.lo.to_bits(), lat.hi.to_bits()],
            [lo, hi],
            "{a:016x}, {b:016x}"
        );
    }
}
