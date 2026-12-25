//! When the scalar result of a MEOS function answers nothing, as the catalog's
//! `shape.noAnswerTest` states it: each function takes the result of the MEOS
//! function of its name and is true when that result answers nothing.
//!
//! sys/allowlist.py writes this file from the MEOS-API catalog, as it writes
//! allowlist.txt, and sys/regenerate.sh runs it.

/// `acontains_cbuffer_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn acontains_cbuffer_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `acontains_geo_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn acontains_geo_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `acontains_geo_tgeo` answers nothing when its result is `< 0`.
#[inline]
pub const fn acontains_geo_tgeo(result: i32) -> bool {
    result < 0
}

/// `acontains_geo_trgeometry` answers nothing when its result is `< 0`.
#[inline]
pub const fn acontains_geo_trgeometry(result: i32) -> bool {
    result < 0
}

/// `acontains_tcbuffer_cbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn acontains_tcbuffer_cbuffer(result: i32) -> bool {
    result < 0
}

/// `acontains_tcbuffer_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn acontains_tcbuffer_geo(result: i32) -> bool {
    result < 0
}

/// `acontains_tcbuffer_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn acontains_tcbuffer_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `acontains_tgeo_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn acontains_tgeo_geo(result: i32) -> bool {
    result < 0
}

/// `acontains_tgeo_tgeo` answers nothing when its result is `< 0`.
#[inline]
pub const fn acontains_tgeo_tgeo(result: i32) -> bool {
    result < 0
}

/// `acovers_cbuffer_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn acovers_cbuffer_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `acovers_geo_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn acovers_geo_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `acovers_geo_tgeo` answers nothing when its result is `< 0`.
#[inline]
pub const fn acovers_geo_tgeo(result: i32) -> bool {
    result < 0
}

/// `acovers_geo_trgeometry` answers nothing when its result is `< 0`.
#[inline]
pub const fn acovers_geo_trgeometry(result: i32) -> bool {
    result < 0
}

/// `acovers_tcbuffer_cbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn acovers_tcbuffer_cbuffer(result: i32) -> bool {
    result < 0
}

/// `acovers_tcbuffer_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn acovers_tcbuffer_geo(result: i32) -> bool {
    result < 0
}

/// `acovers_tcbuffer_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn acovers_tcbuffer_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `acovers_tgeo_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn acovers_tgeo_geo(result: i32) -> bool {
    result < 0
}

/// `acovers_tgeo_tgeo` answers nothing when its result is `< 0`.
#[inline]
pub const fn acovers_tgeo_tgeo(result: i32) -> bool {
    result < 0
}

/// `acovers_trgeometry_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn acovers_trgeometry_geo(result: i32) -> bool {
    result < 0
}

/// `adisjoint_cbuffer_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn adisjoint_cbuffer_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `adisjoint_geo_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn adisjoint_geo_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `adisjoint_geo_tgeo` answers nothing when its result is `< 0`.
#[inline]
pub const fn adisjoint_geo_tgeo(result: i32) -> bool {
    result < 0
}

/// `adisjoint_tcbuffer_cbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn adisjoint_tcbuffer_cbuffer(result: i32) -> bool {
    result < 0
}

/// `adisjoint_tcbuffer_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn adisjoint_tcbuffer_geo(result: i32) -> bool {
    result < 0
}

/// `adisjoint_tcbuffer_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn adisjoint_tcbuffer_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `adisjoint_tgeo_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn adisjoint_tgeo_geo(result: i32) -> bool {
    result < 0
}

/// `adisjoint_tgeo_tgeo` answers nothing when its result is `< 0`.
#[inline]
pub const fn adisjoint_tgeo_tgeo(result: i32) -> bool {
    result < 0
}

/// `adisjoint_trgeometry_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn adisjoint_trgeometry_geo(result: i32) -> bool {
    result < 0
}

/// `adisjoint_trgeometry_trgeometry` answers nothing when its result is `< 0`.
#[inline]
pub const fn adisjoint_trgeometry_trgeometry(result: i32) -> bool {
    result < 0
}

/// `adwithin_cbuffer_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn adwithin_cbuffer_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `adwithin_geo_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn adwithin_geo_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `adwithin_geo_tgeo` answers nothing when its result is `< 0`.
#[inline]
pub const fn adwithin_geo_tgeo(result: i32) -> bool {
    result < 0
}

/// `adwithin_tcbuffer_cbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn adwithin_tcbuffer_cbuffer(result: i32) -> bool {
    result < 0
}

/// `adwithin_tcbuffer_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn adwithin_tcbuffer_geo(result: i32) -> bool {
    result < 0
}

/// `adwithin_tcbuffer_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn adwithin_tcbuffer_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `adwithin_tgeo_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn adwithin_tgeo_geo(result: i32) -> bool {
    result < 0
}

/// `adwithin_tgeo_tgeo` answers nothing when its result is `< 0`.
#[inline]
pub const fn adwithin_tgeo_tgeo(result: i32) -> bool {
    result < 0
}

/// `adwithin_trgeometry_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn adwithin_trgeometry_geo(result: i32) -> bool {
    result < 0
}

/// `adwithin_trgeometry_trgeometry` answers nothing when its result is `< 0`.
#[inline]
pub const fn adwithin_trgeometry_trgeometry(result: i32) -> bool {
    result < 0
}

/// `aintersects_cbuffer_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn aintersects_cbuffer_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `aintersects_geo_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn aintersects_geo_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `aintersects_geo_tgeo` answers nothing when its result is `< 0`.
#[inline]
pub const fn aintersects_geo_tgeo(result: i32) -> bool {
    result < 0
}

/// `aintersects_tcbuffer_cbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn aintersects_tcbuffer_cbuffer(result: i32) -> bool {
    result < 0
}

/// `aintersects_tcbuffer_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn aintersects_tcbuffer_geo(result: i32) -> bool {
    result < 0
}

/// `aintersects_tcbuffer_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn aintersects_tcbuffer_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `aintersects_tgeo_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn aintersects_tgeo_geo(result: i32) -> bool {
    result < 0
}

/// `aintersects_tgeo_tgeo` answers nothing when its result is `< 0`.
#[inline]
pub const fn aintersects_tgeo_tgeo(result: i32) -> bool {
    result < 0
}

/// `aintersects_trgeometry_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn aintersects_trgeometry_geo(result: i32) -> bool {
    result < 0
}

/// `aintersects_trgeometry_trgeometry` answers nothing when its result is `< 0`.
#[inline]
pub const fn aintersects_trgeometry_trgeometry(result: i32) -> bool {
    result < 0
}

/// `always_eq_cbuffer_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_eq_cbuffer_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `always_eq_geo_tgeo` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_eq_geo_tgeo(result: i32) -> bool {
    result < 0
}

/// `always_eq_geo_trgeometry` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_eq_geo_trgeometry(result: i32) -> bool {
    result < 0
}

/// `always_eq_h3indexset_th3index` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_eq_h3indexset_th3index(result: i32) -> bool {
    result < 0
}

/// `always_eq_jsonb_tjsonb` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_eq_jsonb_tjsonb(result: i32) -> bool {
    result < 0
}

/// `always_eq_pcpatch_tpcpatch` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_eq_pcpatch_tpcpatch(result: i32) -> bool {
    result < 0
}

/// `always_eq_pcpoint_tpcpoint` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_eq_pcpoint_tpcpoint(result: i32) -> bool {
    result < 0
}

/// `always_eq_pose_tpose` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_eq_pose_tpose(result: i32) -> bool {
    result < 0
}

/// `always_eq_posechain_tposechain` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_eq_posechain_tposechain(result: i32) -> bool {
    result < 0
}

/// `always_eq_quadbinset_tquadbin` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_eq_quadbinset_tquadbin(result: i32) -> bool {
    result < 0
}

/// `always_eq_s2cellset_ts2cell` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_eq_s2cellset_ts2cell(result: i32) -> bool {
    result < 0
}

/// `always_eq_tcbuffer_cbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_eq_tcbuffer_cbuffer(result: i32) -> bool {
    result < 0
}

/// `always_eq_tcbuffer_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_eq_tcbuffer_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `always_eq_temporal_temporal` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_eq_temporal_temporal(result: i32) -> bool {
    result < 0
}

/// `always_eq_tgeo_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_eq_tgeo_geo(result: i32) -> bool {
    result < 0
}

/// `always_eq_tgeo_tgeo` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_eq_tgeo_tgeo(result: i32) -> bool {
    result < 0
}

/// `always_eq_th3index_h3indexset` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_eq_th3index_h3indexset(result: i32) -> bool {
    result < 0
}

/// `always_eq_tjsonb_jsonb` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_eq_tjsonb_jsonb(result: i32) -> bool {
    result < 0
}

/// `always_eq_tjsonb_tjsonb` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_eq_tjsonb_tjsonb(result: i32) -> bool {
    result < 0
}

/// `always_eq_tnpoint_tnpoint` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_eq_tnpoint_tnpoint(result: i32) -> bool {
    result < 0
}

/// `always_eq_tpcpatch_pcpatch` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_eq_tpcpatch_pcpatch(result: i32) -> bool {
    result < 0
}

/// `always_eq_tpcpatch_tpcpatch` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_eq_tpcpatch_tpcpatch(result: i32) -> bool {
    result < 0
}

/// `always_eq_tpcpoint_pcpoint` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_eq_tpcpoint_pcpoint(result: i32) -> bool {
    result < 0
}

/// `always_eq_tpcpoint_tpcpoint` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_eq_tpcpoint_tpcpoint(result: i32) -> bool {
    result < 0
}

/// `always_eq_tpose_pose` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_eq_tpose_pose(result: i32) -> bool {
    result < 0
}

/// `always_eq_tpose_tpose` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_eq_tpose_tpose(result: i32) -> bool {
    result < 0
}

/// `always_eq_tposechain_posechain` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_eq_tposechain_posechain(result: i32) -> bool {
    result < 0
}

/// `always_eq_tposechain_tposechain` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_eq_tposechain_tposechain(result: i32) -> bool {
    result < 0
}

/// `always_eq_tquadbin_quadbinset` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_eq_tquadbin_quadbinset(result: i32) -> bool {
    result < 0
}

/// `always_eq_trgeometry_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_eq_trgeometry_geo(result: i32) -> bool {
    result < 0
}

/// `always_eq_trgeometry_trgeometry` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_eq_trgeometry_trgeometry(result: i32) -> bool {
    result < 0
}

/// `always_eq_ts2cell_s2cellset` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_eq_ts2cell_s2cellset(result: i32) -> bool {
    result < 0
}

/// `always_ge_temporal_temporal` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_ge_temporal_temporal(result: i32) -> bool {
    result < 0
}

/// `always_gt_temporal_temporal` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_gt_temporal_temporal(result: i32) -> bool {
    result < 0
}

/// `always_le_temporal_temporal` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_le_temporal_temporal(result: i32) -> bool {
    result < 0
}

/// `always_lt_temporal_temporal` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_lt_temporal_temporal(result: i32) -> bool {
    result < 0
}

/// `always_ne_cbuffer_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_ne_cbuffer_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `always_ne_geo_tgeo` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_ne_geo_tgeo(result: i32) -> bool {
    result < 0
}

/// `always_ne_geo_trgeometry` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_ne_geo_trgeometry(result: i32) -> bool {
    result < 0
}

/// `always_ne_jsonb_tjsonb` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_ne_jsonb_tjsonb(result: i32) -> bool {
    result < 0
}

/// `always_ne_pcpatch_tpcpatch` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_ne_pcpatch_tpcpatch(result: i32) -> bool {
    result < 0
}

/// `always_ne_pcpoint_tpcpoint` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_ne_pcpoint_tpcpoint(result: i32) -> bool {
    result < 0
}

/// `always_ne_pose_tpose` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_ne_pose_tpose(result: i32) -> bool {
    result < 0
}

/// `always_ne_posechain_tposechain` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_ne_posechain_tposechain(result: i32) -> bool {
    result < 0
}

/// `always_ne_tcbuffer_cbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_ne_tcbuffer_cbuffer(result: i32) -> bool {
    result < 0
}

/// `always_ne_tcbuffer_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_ne_tcbuffer_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `always_ne_temporal_temporal` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_ne_temporal_temporal(result: i32) -> bool {
    result < 0
}

/// `always_ne_tgeo_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_ne_tgeo_geo(result: i32) -> bool {
    result < 0
}

/// `always_ne_tgeo_tgeo` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_ne_tgeo_tgeo(result: i32) -> bool {
    result < 0
}

/// `always_ne_tjsonb_jsonb` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_ne_tjsonb_jsonb(result: i32) -> bool {
    result < 0
}

/// `always_ne_tjsonb_tjsonb` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_ne_tjsonb_tjsonb(result: i32) -> bool {
    result < 0
}

/// `always_ne_tnpoint_tnpoint` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_ne_tnpoint_tnpoint(result: i32) -> bool {
    result < 0
}

/// `always_ne_tpcpatch_pcpatch` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_ne_tpcpatch_pcpatch(result: i32) -> bool {
    result < 0
}

/// `always_ne_tpcpatch_tpcpatch` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_ne_tpcpatch_tpcpatch(result: i32) -> bool {
    result < 0
}

/// `always_ne_tpcpoint_pcpoint` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_ne_tpcpoint_pcpoint(result: i32) -> bool {
    result < 0
}

/// `always_ne_tpcpoint_tpcpoint` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_ne_tpcpoint_tpcpoint(result: i32) -> bool {
    result < 0
}

/// `always_ne_tpose_pose` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_ne_tpose_pose(result: i32) -> bool {
    result < 0
}

/// `always_ne_tpose_tpose` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_ne_tpose_tpose(result: i32) -> bool {
    result < 0
}

/// `always_ne_tposechain_posechain` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_ne_tposechain_posechain(result: i32) -> bool {
    result < 0
}

/// `always_ne_tposechain_tposechain` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_ne_tposechain_tposechain(result: i32) -> bool {
    result < 0
}

/// `always_ne_trgeometry_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_ne_trgeometry_geo(result: i32) -> bool {
    result < 0
}

/// `always_ne_trgeometry_trgeometry` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_ne_trgeometry_trgeometry(result: i32) -> bool {
    result < 0
}

/// `always_overlaps_stbox_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_overlaps_stbox_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `always_overlaps_stbox_tcellindex` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_overlaps_stbox_tcellindex(result: i32) -> bool {
    result < 0
}

/// `always_overlaps_stbox_tgeo` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_overlaps_stbox_tgeo(result: i32) -> bool {
    result < 0
}

/// `always_overlaps_stbox_tnpoint` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_overlaps_stbox_tnpoint(result: i32) -> bool {
    result < 0
}

/// `always_overlaps_stbox_tpose` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_overlaps_stbox_tpose(result: i32) -> bool {
    result < 0
}

/// `always_overlaps_stbox_tposechain` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_overlaps_stbox_tposechain(result: i32) -> bool {
    result < 0
}

/// `always_overlaps_stbox_trgeometry` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_overlaps_stbox_trgeometry(result: i32) -> bool {
    result < 0
}

/// `always_overlaps_tbox_tnumber` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_overlaps_tbox_tnumber(result: i32) -> bool {
    result < 0
}

/// `always_overlaps_tcbuffer_stbox` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_overlaps_tcbuffer_stbox(result: i32) -> bool {
    result < 0
}

/// `always_overlaps_tcbuffer_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_overlaps_tcbuffer_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `always_overlaps_tcellindex_stbox` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_overlaps_tcellindex_stbox(result: i32) -> bool {
    result < 0
}

/// `always_overlaps_temporal_temporal` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_overlaps_temporal_temporal(result: i32) -> bool {
    result < 0
}

/// `always_overlaps_temporal_tstzspan` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_overlaps_temporal_tstzspan(result: i32) -> bool {
    result < 0
}

/// `always_overlaps_temporal_tstzspanset` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_overlaps_temporal_tstzspanset(result: i32) -> bool {
    result < 0
}

/// `always_overlaps_tgeo_stbox` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_overlaps_tgeo_stbox(result: i32) -> bool {
    result < 0
}

/// `always_overlaps_tgeo_tgeo` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_overlaps_tgeo_tgeo(result: i32) -> bool {
    result < 0
}

/// `always_overlaps_tnpoint_stbox` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_overlaps_tnpoint_stbox(result: i32) -> bool {
    result < 0
}

/// `always_overlaps_tnpoint_tnpoint` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_overlaps_tnpoint_tnpoint(result: i32) -> bool {
    result < 0
}

/// `always_overlaps_tnumber_tbox` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_overlaps_tnumber_tbox(result: i32) -> bool {
    result < 0
}

/// `always_overlaps_tpcbox_tpcpatch` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_overlaps_tpcbox_tpcpatch(result: i32) -> bool {
    result < 0
}

/// `always_overlaps_tpcbox_tpcpoint` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_overlaps_tpcbox_tpcpoint(result: i32) -> bool {
    result < 0
}

/// `always_overlaps_tpcpatch_tpcbox` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_overlaps_tpcpatch_tpcbox(result: i32) -> bool {
    result < 0
}

/// `always_overlaps_tpcpoint_tpcbox` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_overlaps_tpcpoint_tpcbox(result: i32) -> bool {
    result < 0
}

/// `always_overlaps_tpose_stbox` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_overlaps_tpose_stbox(result: i32) -> bool {
    result < 0
}

/// `always_overlaps_tpose_tpose` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_overlaps_tpose_tpose(result: i32) -> bool {
    result < 0
}

/// `always_overlaps_tposechain_stbox` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_overlaps_tposechain_stbox(result: i32) -> bool {
    result < 0
}

/// `always_overlaps_trgeometry_stbox` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_overlaps_trgeometry_stbox(result: i32) -> bool {
    result < 0
}

/// `always_overlaps_tstzspan_temporal` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_overlaps_tstzspan_temporal(result: i32) -> bool {
    result < 0
}

/// `always_overlaps_tstzspanset_temporal` answers nothing when its result is `< 0`.
#[inline]
pub const fn always_overlaps_tstzspanset_temporal(result: i32) -> bool {
    result < 0
}

/// `araster_tile_value` answers nothing when its result is `< 0`.
#[inline]
pub const fn araster_tile_value(result: i32) -> bool {
    result < 0
}

/// `araster_tile_value_array` answers nothing when its result is `< 0`.
#[inline]
pub const fn araster_tile_value_array(result: i32) -> bool {
    result < 0
}

/// `araster_tile_value_series` answers nothing when its result is `< 0`.
#[inline]
pub const fn araster_tile_value_series(result: i32) -> bool {
    result < 0
}

/// `araster_value` answers nothing when its result is `< 0`.
#[inline]
pub const fn araster_value(result: i32) -> bool {
    result < 0
}

/// `araster_value_gdal` answers nothing when its result is `< 0`.
#[inline]
pub const fn araster_value_gdal(result: i32) -> bool {
    result < 0
}

/// `araster_value_series` answers nothing when its result is `< 0`.
#[inline]
pub const fn araster_value_series(result: i32) -> bool {
    result < 0
}

/// `atouches_cbuffer_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn atouches_cbuffer_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `atouches_geo_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn atouches_geo_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `atouches_geo_tgeo` answers nothing when its result is `< 0`.
#[inline]
pub const fn atouches_geo_tgeo(result: i32) -> bool {
    result < 0
}

/// `atouches_geo_tpoint` answers nothing when its result is `< 0`.
#[inline]
pub const fn atouches_geo_tpoint(result: i32) -> bool {
    result < 0
}

/// `atouches_tcbuffer_cbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn atouches_tcbuffer_cbuffer(result: i32) -> bool {
    result < 0
}

/// `atouches_tcbuffer_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn atouches_tcbuffer_geo(result: i32) -> bool {
    result < 0
}

/// `atouches_tcbuffer_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn atouches_tcbuffer_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `atouches_tgeo_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn atouches_tgeo_geo(result: i32) -> bool {
    result < 0
}

/// `atouches_tgeo_tgeo` answers nothing when its result is `< 0`.
#[inline]
pub const fn atouches_tgeo_tgeo(result: i32) -> bool {
    result < 0
}

/// `atouches_tpoint_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn atouches_tpoint_geo(result: i32) -> bool {
    result < 0
}

/// `atouches_trgeometry_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn atouches_trgeometry_geo(result: i32) -> bool {
    result < 0
}

/// `cbuffer_radius` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn cbuffer_radius(result: f64) -> bool {
    result < 0.0
}

/// `contains_cbuffer_cbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn contains_cbuffer_cbuffer(result: i32) -> bool {
    result < 0
}

/// `covers_cbuffer_cbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn covers_cbuffer_cbuffer(result: i32) -> bool {
    result < 0
}

/// `disjoint_cbuffer_cbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn disjoint_cbuffer_cbuffer(result: i32) -> bool {
    result < 0
}

/// `distance_cbuffer_cbuffer` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn distance_cbuffer_cbuffer(result: f64) -> bool {
    result < 0.0
}

/// `distance_cbuffer_geo` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn distance_cbuffer_geo(result: f64) -> bool {
    result < 0.0
}

/// `distance_cbuffer_stbox` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn distance_cbuffer_stbox(result: f64) -> bool {
    result < 0.0
}

/// `distance_geoset_geoset` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn distance_geoset_geoset(result: f64) -> bool {
    result < 0.0
}

/// `distance_pose_geo` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn distance_pose_geo(result: f64) -> bool {
    result < 0.0
}

/// `distance_pose_pose` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn distance_pose_pose(result: f64) -> bool {
    result < 0.0
}

/// `distance_pose_stbox` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn distance_pose_stbox(result: f64) -> bool {
    result < 0.0
}

/// `distance_posechain_geo` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn distance_posechain_geo(result: f64) -> bool {
    result < 0.0
}

/// `distance_posechain_posechain` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn distance_posechain_posechain(result: f64) -> bool {
    result < 0.0
}

/// `distance_posechain_stbox` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn distance_posechain_stbox(result: f64) -> bool {
    result < 0.0
}

/// `distance_set_geo` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn distance_set_geo(result: f64) -> bool {
    result < 0.0
}

/// `dwithin_cbuffer_cbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn dwithin_cbuffer_cbuffer(result: i32) -> bool {
    result < 0
}

/// `econtains_cbuffer_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn econtains_cbuffer_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `econtains_geo_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn econtains_geo_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `econtains_geo_tgeo` answers nothing when its result is `< 0`.
#[inline]
pub const fn econtains_geo_tgeo(result: i32) -> bool {
    result < 0
}

/// `econtains_geo_trgeometry` answers nothing when its result is `< 0`.
#[inline]
pub const fn econtains_geo_trgeometry(result: i32) -> bool {
    result < 0
}

/// `econtains_tcbuffer_cbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn econtains_tcbuffer_cbuffer(result: i32) -> bool {
    result < 0
}

/// `econtains_tcbuffer_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn econtains_tcbuffer_geo(result: i32) -> bool {
    result < 0
}

/// `econtains_tcbuffer_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn econtains_tcbuffer_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `econtains_tgeo_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn econtains_tgeo_geo(result: i32) -> bool {
    result < 0
}

/// `econtains_tgeo_tgeo` answers nothing when its result is `< 0`.
#[inline]
pub const fn econtains_tgeo_tgeo(result: i32) -> bool {
    result < 0
}

/// `ecovers_cbuffer_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn ecovers_cbuffer_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `ecovers_geo_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn ecovers_geo_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `ecovers_geo_tgeo` answers nothing when its result is `< 0`.
#[inline]
pub const fn ecovers_geo_tgeo(result: i32) -> bool {
    result < 0
}

/// `ecovers_geo_trgeometry` answers nothing when its result is `< 0`.
#[inline]
pub const fn ecovers_geo_trgeometry(result: i32) -> bool {
    result < 0
}

/// `ecovers_tcbuffer_cbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn ecovers_tcbuffer_cbuffer(result: i32) -> bool {
    result < 0
}

/// `ecovers_tcbuffer_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn ecovers_tcbuffer_geo(result: i32) -> bool {
    result < 0
}

/// `ecovers_tcbuffer_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn ecovers_tcbuffer_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `ecovers_tgeo_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn ecovers_tgeo_geo(result: i32) -> bool {
    result < 0
}

/// `ecovers_tgeo_tgeo` answers nothing when its result is `< 0`.
#[inline]
pub const fn ecovers_tgeo_tgeo(result: i32) -> bool {
    result < 0
}

/// `ecovers_trgeometry_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn ecovers_trgeometry_geo(result: i32) -> bool {
    result < 0
}

/// `edisjoint_cbuffer_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn edisjoint_cbuffer_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `edisjoint_geo_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn edisjoint_geo_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `edisjoint_geo_tgeo` answers nothing when its result is `< 0`.
#[inline]
pub const fn edisjoint_geo_tgeo(result: i32) -> bool {
    result < 0
}

/// `edisjoint_tcbuffer_cbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn edisjoint_tcbuffer_cbuffer(result: i32) -> bool {
    result < 0
}

/// `edisjoint_tcbuffer_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn edisjoint_tcbuffer_geo(result: i32) -> bool {
    result < 0
}

/// `edisjoint_tcbuffer_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn edisjoint_tcbuffer_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `edisjoint_tgeo_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn edisjoint_tgeo_geo(result: i32) -> bool {
    result < 0
}

/// `edisjoint_tgeo_tgeo` answers nothing when its result is `< 0`.
#[inline]
pub const fn edisjoint_tgeo_tgeo(result: i32) -> bool {
    result < 0
}

/// `edisjoint_trgeometry_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn edisjoint_trgeometry_geo(result: i32) -> bool {
    result < 0
}

/// `edisjoint_trgeometry_trgeometry` answers nothing when its result is `< 0`.
#[inline]
pub const fn edisjoint_trgeometry_trgeometry(result: i32) -> bool {
    result < 0
}

/// `edwithin_cbuffer_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn edwithin_cbuffer_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `edwithin_geo_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn edwithin_geo_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `edwithin_geo_tgeo` answers nothing when its result is `< 0`.
#[inline]
pub const fn edwithin_geo_tgeo(result: i32) -> bool {
    result < 0
}

/// `edwithin_tcbuffer_cbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn edwithin_tcbuffer_cbuffer(result: i32) -> bool {
    result < 0
}

/// `edwithin_tcbuffer_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn edwithin_tcbuffer_geo(result: i32) -> bool {
    result < 0
}

/// `edwithin_tcbuffer_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn edwithin_tcbuffer_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `edwithin_tgeo_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn edwithin_tgeo_geo(result: i32) -> bool {
    result < 0
}

/// `edwithin_tgeo_tgeo` answers nothing when its result is `< 0`.
#[inline]
pub const fn edwithin_tgeo_tgeo(result: i32) -> bool {
    result < 0
}

/// `edwithin_trgeometry_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn edwithin_trgeometry_geo(result: i32) -> bool {
    result < 0
}

/// `edwithin_trgeometry_trgeometry` answers nothing when its result is `< 0`.
#[inline]
pub const fn edwithin_trgeometry_trgeometry(result: i32) -> bool {
    result < 0
}

/// `eintersects_cbuffer_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn eintersects_cbuffer_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `eintersects_geo_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn eintersects_geo_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `eintersects_geo_tgeo` answers nothing when its result is `< 0`.
#[inline]
pub const fn eintersects_geo_tgeo(result: i32) -> bool {
    result < 0
}

/// `eintersects_tcbuffer_cbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn eintersects_tcbuffer_cbuffer(result: i32) -> bool {
    result < 0
}

/// `eintersects_tcbuffer_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn eintersects_tcbuffer_geo(result: i32) -> bool {
    result < 0
}

/// `eintersects_tcbuffer_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn eintersects_tcbuffer_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `eintersects_tgeo_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn eintersects_tgeo_geo(result: i32) -> bool {
    result < 0
}

/// `eintersects_tgeo_tgeo` answers nothing when its result is `< 0`.
#[inline]
pub const fn eintersects_tgeo_tgeo(result: i32) -> bool {
    result < 0
}

/// `eintersects_trgeometry_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn eintersects_trgeometry_geo(result: i32) -> bool {
    result < 0
}

/// `eintersects_trgeometry_trgeometry` answers nothing when its result is `< 0`.
#[inline]
pub const fn eintersects_trgeometry_trgeometry(result: i32) -> bool {
    result < 0
}

/// `eraster_tile_value` answers nothing when its result is `< 0`.
#[inline]
pub const fn eraster_tile_value(result: i32) -> bool {
    result < 0
}

/// `eraster_tile_value_array` answers nothing when its result is `< 0`.
#[inline]
pub const fn eraster_tile_value_array(result: i32) -> bool {
    result < 0
}

/// `eraster_tile_value_series` answers nothing when its result is `< 0`.
#[inline]
pub const fn eraster_tile_value_series(result: i32) -> bool {
    result < 0
}

/// `eraster_value` answers nothing when its result is `< 0`.
#[inline]
pub const fn eraster_value(result: i32) -> bool {
    result < 0
}

/// `eraster_value_gdal` answers nothing when its result is `< 0`.
#[inline]
pub const fn eraster_value_gdal(result: i32) -> bool {
    result < 0
}

/// `eraster_value_series` answers nothing when its result is `< 0`.
#[inline]
pub const fn eraster_value_series(result: i32) -> bool {
    result < 0
}

/// `etouches_cbuffer_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn etouches_cbuffer_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `etouches_geo_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn etouches_geo_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `etouches_geo_tgeo` answers nothing when its result is `< 0`.
#[inline]
pub const fn etouches_geo_tgeo(result: i32) -> bool {
    result < 0
}

/// `etouches_geo_tpoint` answers nothing when its result is `< 0`.
#[inline]
pub const fn etouches_geo_tpoint(result: i32) -> bool {
    result < 0
}

/// `etouches_tcbuffer_cbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn etouches_tcbuffer_cbuffer(result: i32) -> bool {
    result < 0
}

/// `etouches_tcbuffer_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn etouches_tcbuffer_geo(result: i32) -> bool {
    result < 0
}

/// `etouches_tcbuffer_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn etouches_tcbuffer_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `etouches_tgeo_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn etouches_tgeo_geo(result: i32) -> bool {
    result < 0
}

/// `etouches_tgeo_tgeo` answers nothing when its result is `< 0`.
#[inline]
pub const fn etouches_tgeo_tgeo(result: i32) -> bool {
    result < 0
}

/// `etouches_tpoint_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn etouches_tpoint_geo(result: i32) -> bool {
    result < 0
}

/// `etouches_trgeometry_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn etouches_trgeometry_geo(result: i32) -> bool {
    result < 0
}

/// `ever_eq_cbuffer_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_eq_cbuffer_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `ever_eq_geo_tgeo` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_eq_geo_tgeo(result: i32) -> bool {
    result < 0
}

/// `ever_eq_geo_trgeometry` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_eq_geo_trgeometry(result: i32) -> bool {
    result < 0
}

/// `ever_eq_h3indexset_th3index` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_eq_h3indexset_th3index(result: i32) -> bool {
    result < 0
}

/// `ever_eq_jsonb_tjsonb` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_eq_jsonb_tjsonb(result: i32) -> bool {
    result < 0
}

/// `ever_eq_pcpatch_tpcpatch` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_eq_pcpatch_tpcpatch(result: i32) -> bool {
    result < 0
}

/// `ever_eq_pcpoint_tpcpoint` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_eq_pcpoint_tpcpoint(result: i32) -> bool {
    result < 0
}

/// `ever_eq_pose_tpose` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_eq_pose_tpose(result: i32) -> bool {
    result < 0
}

/// `ever_eq_posechain_tposechain` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_eq_posechain_tposechain(result: i32) -> bool {
    result < 0
}

/// `ever_eq_quadbinset_tquadbin` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_eq_quadbinset_tquadbin(result: i32) -> bool {
    result < 0
}

/// `ever_eq_s2cellset_ts2cell` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_eq_s2cellset_ts2cell(result: i32) -> bool {
    result < 0
}

/// `ever_eq_tcbuffer_cbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_eq_tcbuffer_cbuffer(result: i32) -> bool {
    result < 0
}

/// `ever_eq_tcbuffer_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_eq_tcbuffer_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `ever_eq_temporal_temporal` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_eq_temporal_temporal(result: i32) -> bool {
    result < 0
}

/// `ever_eq_tgeo_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_eq_tgeo_geo(result: i32) -> bool {
    result < 0
}

/// `ever_eq_tgeo_tgeo` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_eq_tgeo_tgeo(result: i32) -> bool {
    result < 0
}

/// `ever_eq_th3index_h3indexset` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_eq_th3index_h3indexset(result: i32) -> bool {
    result < 0
}

/// `ever_eq_tjsonb_jsonb` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_eq_tjsonb_jsonb(result: i32) -> bool {
    result < 0
}

/// `ever_eq_tjsonb_tjsonb` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_eq_tjsonb_tjsonb(result: i32) -> bool {
    result < 0
}

/// `ever_eq_tnpoint_tnpoint` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_eq_tnpoint_tnpoint(result: i32) -> bool {
    result < 0
}

/// `ever_eq_tpcpatch_pcpatch` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_eq_tpcpatch_pcpatch(result: i32) -> bool {
    result < 0
}

/// `ever_eq_tpcpatch_tpcpatch` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_eq_tpcpatch_tpcpatch(result: i32) -> bool {
    result < 0
}

/// `ever_eq_tpcpoint_pcpoint` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_eq_tpcpoint_pcpoint(result: i32) -> bool {
    result < 0
}

/// `ever_eq_tpcpoint_tpcpoint` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_eq_tpcpoint_tpcpoint(result: i32) -> bool {
    result < 0
}

/// `ever_eq_tpose_pose` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_eq_tpose_pose(result: i32) -> bool {
    result < 0
}

/// `ever_eq_tpose_tpose` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_eq_tpose_tpose(result: i32) -> bool {
    result < 0
}

/// `ever_eq_tposechain_posechain` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_eq_tposechain_posechain(result: i32) -> bool {
    result < 0
}

/// `ever_eq_tposechain_tposechain` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_eq_tposechain_tposechain(result: i32) -> bool {
    result < 0
}

/// `ever_eq_tquadbin_quadbinset` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_eq_tquadbin_quadbinset(result: i32) -> bool {
    result < 0
}

/// `ever_eq_trgeometry_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_eq_trgeometry_geo(result: i32) -> bool {
    result < 0
}

/// `ever_eq_trgeometry_trgeometry` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_eq_trgeometry_trgeometry(result: i32) -> bool {
    result < 0
}

/// `ever_eq_ts2cell_s2cellset` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_eq_ts2cell_s2cellset(result: i32) -> bool {
    result < 0
}

/// `ever_ge_temporal_temporal` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_ge_temporal_temporal(result: i32) -> bool {
    result < 0
}

/// `ever_gt_temporal_temporal` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_gt_temporal_temporal(result: i32) -> bool {
    result < 0
}

/// `ever_le_temporal_temporal` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_le_temporal_temporal(result: i32) -> bool {
    result < 0
}

/// `ever_lt_temporal_temporal` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_lt_temporal_temporal(result: i32) -> bool {
    result < 0
}

/// `ever_ne_cbuffer_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_ne_cbuffer_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `ever_ne_geo_tgeo` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_ne_geo_tgeo(result: i32) -> bool {
    result < 0
}

/// `ever_ne_geo_trgeometry` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_ne_geo_trgeometry(result: i32) -> bool {
    result < 0
}

/// `ever_ne_jsonb_tjsonb` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_ne_jsonb_tjsonb(result: i32) -> bool {
    result < 0
}

/// `ever_ne_pcpatch_tpcpatch` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_ne_pcpatch_tpcpatch(result: i32) -> bool {
    result < 0
}

/// `ever_ne_pcpoint_tpcpoint` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_ne_pcpoint_tpcpoint(result: i32) -> bool {
    result < 0
}

/// `ever_ne_pose_tpose` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_ne_pose_tpose(result: i32) -> bool {
    result < 0
}

/// `ever_ne_posechain_tposechain` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_ne_posechain_tposechain(result: i32) -> bool {
    result < 0
}

/// `ever_ne_tcbuffer_cbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_ne_tcbuffer_cbuffer(result: i32) -> bool {
    result < 0
}

/// `ever_ne_tcbuffer_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_ne_tcbuffer_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `ever_ne_temporal_temporal` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_ne_temporal_temporal(result: i32) -> bool {
    result < 0
}

/// `ever_ne_tgeo_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_ne_tgeo_geo(result: i32) -> bool {
    result < 0
}

/// `ever_ne_tgeo_tgeo` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_ne_tgeo_tgeo(result: i32) -> bool {
    result < 0
}

/// `ever_ne_tjsonb_jsonb` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_ne_tjsonb_jsonb(result: i32) -> bool {
    result < 0
}

/// `ever_ne_tjsonb_tjsonb` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_ne_tjsonb_tjsonb(result: i32) -> bool {
    result < 0
}

/// `ever_ne_tnpoint_tnpoint` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_ne_tnpoint_tnpoint(result: i32) -> bool {
    result < 0
}

/// `ever_ne_tpcpatch_pcpatch` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_ne_tpcpatch_pcpatch(result: i32) -> bool {
    result < 0
}

/// `ever_ne_tpcpatch_tpcpatch` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_ne_tpcpatch_tpcpatch(result: i32) -> bool {
    result < 0
}

/// `ever_ne_tpcpoint_pcpoint` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_ne_tpcpoint_pcpoint(result: i32) -> bool {
    result < 0
}

/// `ever_ne_tpcpoint_tpcpoint` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_ne_tpcpoint_tpcpoint(result: i32) -> bool {
    result < 0
}

/// `ever_ne_tpose_pose` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_ne_tpose_pose(result: i32) -> bool {
    result < 0
}

/// `ever_ne_tpose_tpose` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_ne_tpose_tpose(result: i32) -> bool {
    result < 0
}

/// `ever_ne_tposechain_posechain` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_ne_tposechain_posechain(result: i32) -> bool {
    result < 0
}

/// `ever_ne_tposechain_tposechain` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_ne_tposechain_tposechain(result: i32) -> bool {
    result < 0
}

/// `ever_ne_trgeometry_geo` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_ne_trgeometry_geo(result: i32) -> bool {
    result < 0
}

/// `ever_ne_trgeometry_trgeometry` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_ne_trgeometry_trgeometry(result: i32) -> bool {
    result < 0
}

/// `ever_overlaps_stbox_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_overlaps_stbox_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `ever_overlaps_stbox_tcellindex` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_overlaps_stbox_tcellindex(result: i32) -> bool {
    result < 0
}

/// `ever_overlaps_stbox_tgeo` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_overlaps_stbox_tgeo(result: i32) -> bool {
    result < 0
}

/// `ever_overlaps_stbox_tnpoint` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_overlaps_stbox_tnpoint(result: i32) -> bool {
    result < 0
}

/// `ever_overlaps_stbox_tpose` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_overlaps_stbox_tpose(result: i32) -> bool {
    result < 0
}

/// `ever_overlaps_stbox_tposechain` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_overlaps_stbox_tposechain(result: i32) -> bool {
    result < 0
}

/// `ever_overlaps_stbox_trgeometry` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_overlaps_stbox_trgeometry(result: i32) -> bool {
    result < 0
}

/// `ever_overlaps_tbox_tnumber` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_overlaps_tbox_tnumber(result: i32) -> bool {
    result < 0
}

/// `ever_overlaps_tcbuffer_stbox` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_overlaps_tcbuffer_stbox(result: i32) -> bool {
    result < 0
}

/// `ever_overlaps_tcbuffer_tcbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_overlaps_tcbuffer_tcbuffer(result: i32) -> bool {
    result < 0
}

/// `ever_overlaps_tcellindex_stbox` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_overlaps_tcellindex_stbox(result: i32) -> bool {
    result < 0
}

/// `ever_overlaps_temporal_temporal` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_overlaps_temporal_temporal(result: i32) -> bool {
    result < 0
}

/// `ever_overlaps_temporal_tstzspan` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_overlaps_temporal_tstzspan(result: i32) -> bool {
    result < 0
}

/// `ever_overlaps_temporal_tstzspanset` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_overlaps_temporal_tstzspanset(result: i32) -> bool {
    result < 0
}

/// `ever_overlaps_tgeo_stbox` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_overlaps_tgeo_stbox(result: i32) -> bool {
    result < 0
}

/// `ever_overlaps_tgeo_tgeo` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_overlaps_tgeo_tgeo(result: i32) -> bool {
    result < 0
}

/// `ever_overlaps_tnpoint_stbox` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_overlaps_tnpoint_stbox(result: i32) -> bool {
    result < 0
}

/// `ever_overlaps_tnpoint_tnpoint` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_overlaps_tnpoint_tnpoint(result: i32) -> bool {
    result < 0
}

/// `ever_overlaps_tnumber_tbox` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_overlaps_tnumber_tbox(result: i32) -> bool {
    result < 0
}

/// `ever_overlaps_tpcbox_tpcpatch` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_overlaps_tpcbox_tpcpatch(result: i32) -> bool {
    result < 0
}

/// `ever_overlaps_tpcbox_tpcpoint` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_overlaps_tpcbox_tpcpoint(result: i32) -> bool {
    result < 0
}

/// `ever_overlaps_tpcpatch_tpcbox` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_overlaps_tpcpatch_tpcbox(result: i32) -> bool {
    result < 0
}

/// `ever_overlaps_tpcpoint_tpcbox` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_overlaps_tpcpoint_tpcbox(result: i32) -> bool {
    result < 0
}

/// `ever_overlaps_tpose_stbox` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_overlaps_tpose_stbox(result: i32) -> bool {
    result < 0
}

/// `ever_overlaps_tpose_tpose` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_overlaps_tpose_tpose(result: i32) -> bool {
    result < 0
}

/// `ever_overlaps_tposechain_stbox` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_overlaps_tposechain_stbox(result: i32) -> bool {
    result < 0
}

/// `ever_overlaps_trgeometry_stbox` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_overlaps_trgeometry_stbox(result: i32) -> bool {
    result < 0
}

/// `ever_overlaps_tstzspan_temporal` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_overlaps_tstzspan_temporal(result: i32) -> bool {
    result < 0
}

/// `ever_overlaps_tstzspanset_temporal` answers nothing when its result is `< 0`.
#[inline]
pub const fn ever_overlaps_tstzspanset_temporal(result: i32) -> bool {
    result < 0
}

/// `geo_area` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn geo_area(result: f64) -> bool {
    result < 0.0
}

/// `geo_distance` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn geo_distance(result: f64) -> bool {
    result < 0.0
}

/// `geo_length` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn geo_length(result: f64) -> bool {
    result < 0.0
}

/// `geo_max_distance` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn geo_max_distance(result: f64) -> bool {
    result < 0.0
}

/// `geo_perimeter` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn geo_perimeter(result: f64) -> bool {
    result < 0.0
}

/// `geo_to_h3index_cell` answers nothing when its result is `== 0`.
#[inline]
pub const fn geo_to_h3index_cell(result: u64) -> bool {
    result == 0
}

/// `intersects_cbuffer_cbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn intersects_cbuffer_cbuffer(result: i32) -> bool {
    result < 0
}

/// `jsonb_path_exists` answers nothing when its result is `< 0`.
#[inline]
pub const fn jsonb_path_exists(result: i32) -> bool {
    result < 0
}

/// `jsonb_path_match` answers nothing when its result is `< 0`.
#[inline]
pub const fn jsonb_path_match(result: i32) -> bool {
    result < 0
}

/// `line_locate_point` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn line_locate_point(result: f64) -> bool {
    result < 0.0
}

/// `meos_pc_schema_ndims` answers nothing when its result is `< 0`.
#[inline]
pub const fn meos_pc_schema_ndims(result: i32) -> bool {
    result < 0
}

/// `meos_pc_schema_srid` answers nothing when its result is `== 1000001`.
#[inline]
pub const fn meos_pc_schema_srid(result: i32) -> bool {
    result == 1000001
}

/// `mindistance_tcbufferarr_tcbufferarr` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn mindistance_tcbufferarr_tcbufferarr(result: f64) -> bool {
    result < 0.0
}

/// `mindistance_tgeoarr_tgeoarr` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn mindistance_tgeoarr_tgeoarr(result: f64) -> bool {
    result < 0.0
}

/// `nad_stbox_geo` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn nad_stbox_geo(result: f64) -> bool {
    result < 0.0
}

/// `nad_stbox_stbox` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn nad_stbox_stbox(result: f64) -> bool {
    result < 0.0
}

/// `nad_tbigint_tbigint` answers nothing when its result is `< 0`.
#[inline]
pub const fn nad_tbigint_tbigint(result: i64) -> bool {
    result < 0
}

/// `nad_tbigint_tbox` answers nothing when its result is `< 0`.
#[inline]
pub const fn nad_tbigint_tbox(result: i64) -> bool {
    result < 0
}

/// `nad_tbox_tbox` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn nad_tbox_tbox(result: f64) -> bool {
    result < 0.0
}

/// `nad_tcbuffer_cbuffer` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn nad_tcbuffer_cbuffer(result: f64) -> bool {
    result < 0.0
}

/// `nad_tcbuffer_geo` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn nad_tcbuffer_geo(result: f64) -> bool {
    result < 0.0
}

/// `nad_tcbuffer_stbox` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn nad_tcbuffer_stbox(result: f64) -> bool {
    result < 0.0
}

/// `nad_tcbuffer_tcbuffer` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn nad_tcbuffer_tcbuffer(result: f64) -> bool {
    result < 0.0
}

/// `nad_tfloat_tbox` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn nad_tfloat_tbox(result: f64) -> bool {
    result < 0.0
}

/// `nad_tfloat_tfloat` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn nad_tfloat_tfloat(result: f64) -> bool {
    result < 0.0
}

/// `nad_tgeo_geo` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn nad_tgeo_geo(result: f64) -> bool {
    result < 0.0
}

/// `nad_tgeo_stbox` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn nad_tgeo_stbox(result: f64) -> bool {
    result < 0.0
}

/// `nad_tgeo_tgeo` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn nad_tgeo_tgeo(result: f64) -> bool {
    result < 0.0
}

/// `nad_tint_tbox` answers nothing when its result is `< 0`.
#[inline]
pub const fn nad_tint_tbox(result: i32) -> bool {
    result < 0
}

/// `nad_tint_tint` answers nothing when its result is `< 0`.
#[inline]
pub const fn nad_tint_tint(result: i32) -> bool {
    result < 0
}

/// `nad_tnpoint_geo` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn nad_tnpoint_geo(result: f64) -> bool {
    result < 0.0
}

/// `nad_tnpoint_npoint` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn nad_tnpoint_npoint(result: f64) -> bool {
    result < 0.0
}

/// `nad_tnpoint_stbox` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn nad_tnpoint_stbox(result: f64) -> bool {
    result < 0.0
}

/// `nad_tnpoint_tnpoint` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn nad_tnpoint_tnpoint(result: f64) -> bool {
    result < 0.0
}

/// `nad_tpcbox_tpcbox` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn nad_tpcbox_tpcbox(result: f64) -> bool {
    result < 0.0
}

/// `nad_tpcpoint_geo` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn nad_tpcpoint_geo(result: f64) -> bool {
    result < 0.0
}

/// `nad_tpointcloud_tpcbox` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn nad_tpointcloud_tpcbox(result: f64) -> bool {
    result < 0.0
}

/// `nad_tpointcloud_tpointcloud` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn nad_tpointcloud_tpointcloud(result: f64) -> bool {
    result < 0.0
}

/// `nad_tpose_geo` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn nad_tpose_geo(result: f64) -> bool {
    result < 0.0
}

/// `nad_tpose_pose` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn nad_tpose_pose(result: f64) -> bool {
    result < 0.0
}

/// `nad_tpose_stbox` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn nad_tpose_stbox(result: f64) -> bool {
    result < 0.0
}

/// `nad_tpose_tpose` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn nad_tpose_tpose(result: f64) -> bool {
    result < 0.0
}

/// `nad_tposechain_geo` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn nad_tposechain_geo(result: f64) -> bool {
    result < 0.0
}

/// `nad_tposechain_posechain` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn nad_tposechain_posechain(result: f64) -> bool {
    result < 0.0
}

/// `nad_tposechain_stbox` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn nad_tposechain_stbox(result: f64) -> bool {
    result < 0.0
}

/// `nad_tposechain_tposechain` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn nad_tposechain_tposechain(result: f64) -> bool {
    result < 0.0
}

/// `nad_trgeometry_geo` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn nad_trgeometry_geo(result: f64) -> bool {
    result < 0.0
}

/// `nad_trgeometry_stbox` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn nad_trgeometry_stbox(result: f64) -> bool {
    result < 0.0
}

/// `nad_trgeometry_tpoint` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn nad_trgeometry_tpoint(result: f64) -> bool {
    result < 0.0
}

/// `nad_trgeometry_trgeometry` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn nad_trgeometry_trgeometry(result: f64) -> bool {
    result < 0.0
}

/// `quadbin_cell_sibling` answers nothing when its result is `== 0`.
#[inline]
pub const fn quadbin_cell_sibling(result: u64) -> bool {
    result == 0
}

/// `stbox_area` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn stbox_area(result: f64) -> bool {
    result < 0.0
}

/// `stbox_perimeter` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn stbox_perimeter(result: f64) -> bool {
    result < 0.0
}

/// `stbox_volume` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn stbox_volume(result: f64) -> bool {
    result < 0.0
}

/// `tcbuffer_space_time_volume` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn tcbuffer_space_time_volume(result: f64) -> bool {
    result < 0.0
}

/// `temporal_average_hausdorff_distance` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn temporal_average_hausdorff_distance(result: f64) -> bool {
    result < 0.0
}

/// `temporal_dyn_time_warp_distance` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn temporal_dyn_time_warp_distance(result: f64) -> bool {
    result < 0.0
}

/// `temporal_frechet_distance` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn temporal_frechet_distance(result: f64) -> bool {
    result < 0.0
}

/// `temporal_hausdorff_distance` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn temporal_hausdorff_distance(result: f64) -> bool {
    result < 0.0
}

/// `temporal_lcss_distance` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn temporal_lcss_distance(result: f64) -> bool {
    result < 0.0
}

/// `tgeo_space_time_volume` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn tgeo_space_time_volume(result: f64) -> bool {
    result < 0.0
}

/// `tnpoint_length` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn tnpoint_length(result: f64) -> bool {
    result < 0.0
}

/// `touches_cbuffer_cbuffer` answers nothing when its result is `< 0`.
#[inline]
pub const fn touches_cbuffer_cbuffer(result: i32) -> bool {
    result < 0
}

/// `tpoint_length` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn tpoint_length(result: f64) -> bool {
    result < 0.0
}

/// `tpointseq_length` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn tpointseq_length(result: f64) -> bool {
    result < 0.0
}

/// `tpointseqset_length` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn tpointseqset_length(result: f64) -> bool {
    result < 0.0
}

/// `trgeometry_length` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn trgeometry_length(result: f64) -> bool {
    result < 0.0
}

/// `trgeometry_space_time_volume` answers nothing when its result is `< 0.0`.
#[inline]
pub const fn trgeometry_space_time_volume(result: f64) -> bool {
    result < 0.0
}
