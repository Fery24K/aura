// The entries of `by_hash::CODE`: data only, read by the code there (which says what
// an entry means); not part of the translator's identity (`crate::sources`): each
// program's cache key takes what applies to it (`crate::emit::rules_for`).
{
// PS_PedTexturedCutOutTint_Zero's entry into its ordered section with no earlier wave to
// wait for: the stretch of the entries of its ten builds below, from the first read of
// s18 (+0x00) to the last read of the exiting wave's id (+0x88). The words are those of
// the title's code but the nine marked.
const POPS_NOTHING_TO_WAIT_FOR: &[u32] = &[
    0xBE81_0380, // +0x00 s_mov_b32 s1, 0 (s_bfe_u32 s1, s18, 28, 2 in the title's code: the packer)
    0xBF80_0000, // +0x04 s_nop 0 (the literal of the s_bfe_u32)
    0x7E18_0F0C, // +0x08 v_cvt_u32_f32 v12, v12
    0x7E1C_0F0E, // +0x0c v_cvt_u32_f32 v14, v14
    0xBE82_0381, // +0x10 s_mov_b32 s2, 1 (s_bfe_u32 s2, s18, 0, 10: the wave's own id)
    0xBF80_0000, // +0x14 s_nop 0
    0x7E16_0F0B, // +0x18 v_cvt_u32_f32 v11, v11
    0x8F01_8101, // +0x1c s_lshl_b32 s1, s1, 1
    0x3418_1886, // +0x20 v_lshlrev_b32 v12, 6, v12
    0x341C_1C8B, // +0x24 v_lshlrev_b32 v14, 11, v14
    0xBE85_0380, // +0x28 s_mov_b32 s5, 0 (s_bfe_u32 s5, s18, 16, 10: the newest overlapped wave's id)
    0xBF80_0000, // +0x2c s_nop 0
    0xBE84_0702, // +0x30 s_not_b32 s4, s2
    0xBE80_0380, // +0x34 s_mov_b32 s0, 0 (s_lshr_b32 s0, s18, 31: whether an earlier wave overlaps)
    0x8801_8101, // +0x38 s_or_b32 s1, s1, 1
    0x8105_0405, // +0x3c s_add_i32 s5, s5, s4
    0xD772_000B, // +0x40 v_or3_b32 v11, v12, v11, v14
    0x043A_170C, // +0x44
    0x7E08_0F04, // +0x48 v_cvt_u32_f32 v4, v4
    0xBF06_8000, // +0x4c s_cmp_eq_u32 s0, 0
    0xB981_1019, // +0x50 s_setreg_b32 hwreg(HW_REG_POPS_PACKER, 0, 3), s1
    0x8580_807E, // +0x54 s_cselect_b64 s[0:1], exec, 0
    0x8102_0481, // +0x58 s_add_i32 s2, 1, s4 (src_pops_exiting_wave_id for the 1)
    0x3418_1690, // +0x5c v_lshlrev_b32 v12, 16, v11
    0x3616_08FF, // +0x60 v_and_b32 v11, lit(0x0000ffff), v4
    0x0000_FFFF, // +0x64
    0xBF08_0502, // +0x68 s_cmp_gt_u32 s2, s5
    0x8582_807E, // +0x6c s_cselect_b64 s[2:3], exec, 0
    0xD76F_0004, // +0x70 v_lshl_or_b32 v4, v11, 4, 15
    0x023D_090B, // +0x74
    0x8880_0200, // +0x78 s_or_b64 s[0:1], s[0:1], s[2:3]
    0x87EA_007E, // +0x7c s_and_b64 vcc, exec, s[0:1]
    0xBF87_0004, // +0x80 s_cbranch_vccnz to +0x94 (past the wait)
    0xBF8E_FFFF, // +0x84 s_sleep 0xffff
    0x8100_0481, // +0x88 s_add_i32 s0, 1, s4 (src_pops_exiting_wave_id for the 1)
];
// The bound on the haze, in the padding after CS_ApplyCombinedDeferred's code: see its entries.
const FOG_HELD: &[u32] = &[
    0xD554_0006, 0x0412_0702, // v_max3_f32 v6, v2, v3, v4: the surface (its brightest channel)
    0xD554_0007, 0x043A_1B0C, // v_max3_f32 v7, v12, v13, v14: the haze before it
    0x0E10_30FF, 0x3C4C_CCCD, // v_mul_legacy_f32 v8, 1/80, v24: the distance, in 80 m
    0xD54B_0008, 0x03FE_1108, 0x3DF5_C28F, // v_fma_f32 v8, v8, v8, 0.12
    0x0E0C_1106, // v_mul_legacy_f32 v6, v6, v8: the most haze there
    0x7E0E_5507, // v_rcp_f32 v7, v7
    0xD507_8006, 0x0002_0F06, // v_mul_legacy_f32 v6, v6, v7 clamp
    0x0E18_1906, 0x0E1A_1B06, 0x0E1C_1D06, // v12, v13, v14 by v6
    0x0E1E_1AFF, 0x3F37_2474, // v_mul_legacy_f32 v15, 0.7154, v13 (the title's, moved)
    0xBF82_FFCA, // s_branch back
];
&[
    // CS_TemporalResolve2_Water (9a33a94e28209a2f). Nerr/larp-nerr
    // f73e22b, via aqu1nex (VODKA #533). Full resolution dispatches
    // four groups per tile. Half resolution still doubles coordinates.
    Code {
        len: 78528,
        fnv: 0x50dd_1599_dd20_8467,
        from: 0x88,
        to: 0xe0,
        every_host: true,
        words: &[
            0x9007_814B, // s7 = s75 >> 1 (half: 0, full: 1)
            0x8F08_8107, // s8 = s7 << 1
            0x9006_080A, // s6 = group >> s8
            0x8111_C110, // s17 = s75 * s75 - 1
            0x8711_110A, // s17 = group & s17
            0x81E0_0781, // s96 = 1 - s7
        ],
    },
    Code {
        len: 78528,
        fnv: 0x50dd_1599_dd20_8467,
        from: 0x1d0,
        to: 0x1d8,
        every_host: true,
        words: &[
            0x3402_1660, // v1 = v11 << s96
            0x3400_1460, // v0 = v10 << s96
        ],
    },
    // PoolBoyVI, VODKA #1285. The nine history candidates are in-bounds
    // integer pixels (0x11e5c..0x11e88). The original multiplies both axes
    // by 0.5 even when equal widths (s[6:7], 0x1b8) skip reconstruction
    // of the previous frame's pixel at 0x11ea8..0x11f48. Convert first
    // and halve only on that reconstruction path. For nonnegative pixels
    // uint(p) >> 1 equals uint(p * 0.5). The last word is s_nop padding.
    Code {
        len: 78528,
        fnv: 0x50dd_1599_dd20_8467,
        from: 0x11e8c,
        to: 0x11ea8,
        every_host: true,
        words: &[
            0x87EA_067E, // s_and_b64 vcc, exec, s[6:7]
            0x7E1C_0F0E, // v_cvt_u32_f32 v14, v14
            0x7E1E_0F0F, // v_cvt_u32_f32 v15, v15
            0xBF87_002B, // s_cbranch_vccnz 0x11f48
            0x2C1C_1C81, // v_lshrrev_b32 v14, 1, v14
            0x2C1E_1E81, // v_lshrrev_b32 v15, 1, v15
        ],
    },
    // Both output formats join at the first store. The three following
    // stores at (+1,0), (0,+1), (+1,+1) belong only to a half-resolution
    // ray. At full resolution they race the lanes for those pixels, even
    // across tile boundaries. The first store is the lane's own pixel.
    // s96 still holds the shift above. Use the nop at 0x12f8c and the
    // waitcnt (a no-op in translation) to branch after that store. Leave
    // VCC for the next format choice at 0x12fa4 unchanged.
    Code {
        len: 78528,
        fnv: 0x50dd_1599_dd20_8467,
        from: 0x12f7c,
        to: 0x12f80,
        every_host: true,
        words: &[0xBF82_0003], // packed output joins at 0x12f8c
    },
    Code {
        len: 78528,
        fnv: 0x50dd_1599_dd20_8467,
        from: 0x12f8c,
        to: 0x12fa4,
        every_host: true,
        words: &[
            0x4A0C_0081, // v_add_nc_u32 v6, 1, v0
            0x87EA_087E, // s_and_b64 vcc, exec, s[8:9]
            0xBF06_8060, // s_cmp_eq_u32 s96, 0
            0xF020_1F08, // image_store at (v0, v1), originally 0x12f9c
            0x0000_0D00,
            0xBF85_008C, // s_cbranch_scc1 0x131d4 (s_endpgm)
        ],
    },
    // Full-resolution reflections (temporal resolves and spatial filters) by zeldapkmn,
    // LarpCity #5225. Backported by MarkPorohnja in VODKA #902.
    // The reflections' temporal resolves, CS_TemporalResolve2_Opaque_FrameStatistics
    // (71883e40620a567a) and TemporalResolve1_Alpha (34992f2b65a789a5): the cache of reflection
    // texels a thread group keeps in LDS, made to hold what a group reads when the reflections
    // are traced at the screen's resolution (`global_illumination_quality` ultra). The console
    // runs both with the reflections at half resolution only, and its builds of them have the
    // cache that fits that.
    //
    // 71883e40620a567a. A group is 8 x 8 pixels, a quarter of a tile. `s46` is
    // `round(screen width / reflection width)` (0x168-0x198): 2 on the console, 1 at ultra. The
    // cache starts at texel `v8, v9 = (pixel & -8) / s46 - 2` (0x16c-0x25c): the group's texels
    // and two more on each side, for the neighbourhood a pixel filters. The fill (0x2a0-0x48c,
    // `for (i = thread; i < 64; i += 64)`: one pass) takes the texel at (x, y) = (i & 7, i >> 3)
    // from there and stores it as entry `x * 8 + y`: the colour's three dwords at
    // 260 + 12 * entry, the sample's position at 4 + 4 * entry. A pixel then reads the entry of
    // its own texel, `x, y = v12, v11 = texel - v8, v9` (0x624, 0x630; the read at 0x668-0x684,
    // made by every pixel when `s52 == s40`, 0x58c), and those of the texels up to two away
    // (0x6c4-0xc1c: `s12` = -2..2 on x, five reads on y), each as `(x << 3) + y`.
    //
    // At half resolution a group lies on 4 x 4 texels: x and y are 2..5, with the neighbours
    // 0..7, the 64 entries. At full resolution it lies on 8 x 8: x and y are 2..9, with the
    // neighbours 0..11. A pixel in the group's columns 6 and 7 then reads entries 66 and up,
    // which nothing wrote, as its own texel, and one in rows 6 and 7 reads
    // `(x + 1) * 8 + (y - 8)`, the texel a column on and eight rows up; a position read at
    // 4 + 4 * entry from entry 64 on is a colour's dword. On the screen: dark vertical lines and
    // fainter horizontal ones every 8 pixels of the render resolution, on every surface with
    // reflections (issue #1474).
    //
    // The layer's cache has 16 entries a column: entry `x * 16 + y`, with (x, y) =
    // (i & 15, i >> 4) for i below 192 (three passes: x 0..15, y 0..11), which holds the texels
    // either resolution reads, each at the (x, y) the console's code has it at. The colours stay
    // at 260 + 12 * entry (entries to 255: up to byte 3332) and the positions go behind them, at
    // 3332 + 4 * entry (up to 4356); `LDS_BYTES` gives both programs the 4,608 bytes that takes
    // (their headers allocate 1,536). The words changed are the fill's two that make (x, y), its
    // test, every `<< 3` that makes an entry of an x (not the `<< 3` of `entry * 12`, which
    // follows a `v_lshlrev_b32 .., 2, entry` each time), and the offset of every access to a
    // position; the stores and reads of colours, and LDS[0], are as they were.
    //
    // The fill's test, `v_cmpx_gt_u32 exec, 0xffffffc0, v7` (0x480), puts in EXEC the threads
    // that leave the loop (those whose index plus 64 does not wrap: all, after the first pass);
    // `v_cmpx_le_u32 exec, 128, v7` puts them there in the pass of index 128 + thread, so every
    // thread makes three passes. `v7` then holds that index, and is next written at 0x4a4 with
    // nothing reading it before. A group fills 192 entries where it filled 64, at half
    // resolution too, where it reads 64 of them.
    //
    // 34992f2b65a789a5: the same cache and layout, filled at 0x2c8-0x484 ((x, y) at 0x2d0 and
    // 0x2d4, the entry at 0x39c, the test at 0x478; `v6`, the index, is next written at 0x490).
    // Its texels are the reflection's (`s10`, 0x150-0x194, is the screen's width over the
    // reflection's), or every second one of them when LDS[0], a bit for each 2 x 2 block of the
    // group's pixels (0x110-0x138), has fewer than five bits set (`s30` = 2, 0x164-0x198). The
    // cache starts at `v1, v10 = (pixel & -8) / (s10 * s30) - 2` (0x19c-0x270), and a pixel's own
    // entry is at `x, y = v7, v8 = (texel >> (s30 - 1)) - v1, v10` (0x770-0x79c): 2..9 when
    // `s10 * s30` is 1. The reads: the pixel's own (0x8c8); three a pass of `s10` = -1..1 (0xa48,
    // 0xb6c, 0xc98: x and y up to two away); and those of the passes of `s14` and `s10` = -1..1
    // at 0xdc0-0x1340 (one or two away: `v26` and `v25` are a pass's two `x << 3`, 0xdd8 and
    // 0xddc, and the position's entry is made at 0x1008 and 0x12b8).
    //
    // 71883e40620a567a: the fill's (x, y).
    Code {
        len: 8512,
        fnv: 0x425f_4f8e_ab8c_7578,
        from: 0x2a8,
        to: 0x2b0,
        every_host: true,
        words: &[
            0x3616_0E8F, // 2a8 v_and_b32 v11, 15, v7 (7): x
            0x2C18_0E84, // 2ac v_lshrrev_b32 v12, 4, v7 (3): y
        ],
    },
    Code {
        len: 8512,
        fnv: 0x425f_4f8e_ab8c_7578,
        from: 0x3a8,
        to: 0x3b0,
        every_host: true,
        words: &[
            0xD746_000B, // 3a8 v_lshl_add_u32 v11, v11, 4, v12 (3): the entry written
            0x0431_090B,
        ],
    },
    // The position's store, and the fill's test: three passes.
    Code {
        len: 8512,
        fnv: 0x425f_4f8e_ab8c_7578,
        from: 0x478,
        to: 0x488,
        every_host: true,
        words: &[
            0xD834_0D04, // 478 ds_write_b32 v19, v12 offset:3332 (offset:4): the position
            0x0000_0C13,
            0x7DA6_0EFF, // 480 v_cmpx_le_u32 exec, 128, v7 (v_cmpx_gt_u32 exec, 0xffffffc0, v7)
            0x0000_0080,
        ],
    },
    // The reads.
    Code {
        len: 8512,
        fnv: 0x425f_4f8e_ab8c_7578,
        from: 0x668,
        to: 0x670,
        every_host: true,
        words: &[
            0xD746_0006, // 668 v_lshl_add_u32 v6, v12, 4, v11 (3): the pixel's own entry
            0x042D_090C,
        ],
    },
    Code {
        len: 8512,
        fnv: 0x425f_4f8e_ab8c_7578,
        from: 0x7e8,
        to: 0x7f0,
        every_host: true,
        words: &[
            0xD747_0027, // 7e8 v_add_lshl_u32 v39, s12, v12, 4 (3): the entries of column x + s12
            0x0212_180C,
        ],
    },
    Code {
        len: 8512,
        fnv: 0x425f_4f8e_ab8c_7578,
        from: 0x868,
        to: 0x870,
        every_host: true,
        words: &[
            0xD8D8_0D04, // 868 ds_read_b32 v43, v43 offset:3332 (offset:4)
            0x2B00_002B,
        ],
    },
    Code {
        len: 8512,
        fnv: 0x425f_4f8e_ab8c_7578,
        from: 0x938,
        to: 0x940,
        every_host: true,
        words: &[
            0xD8D8_0D04, // 938 ds_read_b32 v43, v43 offset:3332 (offset:4)
            0x2B00_002B,
        ],
    },
    Code {
        len: 8512,
        fnv: 0x425f_4f8e_ab8c_7578,
        from: 0xa08,
        to: 0xa10,
        every_host: true,
        words: &[
            0xD8D8_0D04, // a08 ds_read_b32 v43, v43 offset:3332 (offset:4)
            0x2B00_002B,
        ],
    },
    Code {
        len: 8512,
        fnv: 0x425f_4f8e_ab8c_7578,
        from: 0xad8,
        to: 0xae0,
        every_host: true,
        words: &[
            0xD8D8_0D04, // ad8 ds_read_b32 v43, v43 offset:3332 (offset:4)
            0x2B00_002B,
        ],
    },
    Code {
        len: 8512,
        fnv: 0x425f_4f8e_ab8c_7578,
        from: 0xba4,
        to: 0xbac,
        every_host: true,
        words: &[
            0xD8D8_0D04, // ba4 ds_read_b32 v42, v42 offset:3332 (offset:4)
            0x2A00_002A,
        ],
    },
    // 34992f2b65a789a5: the fill's (x, y).
    Code {
        len: 9728,
        fnv: 0x4a91_3b36_d8c4_f41d,
        from: 0x2d0,
        to: 0x2d8,
        every_host: true,
        words: &[
            0x361C_0C8F, // 2d0 v_and_b32 v14, 15, v6 (7): x
            0x2C1E_0C84, // 2d4 v_lshrrev_b32 v15, 4, v6 (3): y
        ],
    },
    Code {
        len: 9728,
        fnv: 0x4a91_3b36_d8c4_f41d,
        from: 0x39c,
        to: 0x3a4,
        every_host: true,
        words: &[
            0xD746_000E, // 39c v_lshl_add_u32 v14, v14, 4, v15 (3): the entry written
            0x043D_090E,
        ],
    },
    // The position's store, and the fill's test: three passes.
    Code {
        len: 9728,
        fnv: 0x4a91_3b36_d8c4_f41d,
        from: 0x470,
        to: 0x480,
        every_host: true,
        words: &[
            0xD834_0D04, // 470 ds_write_b32 v21, v15 offset:3332 (offset:4): the position
            0x0000_0F15,
            0x7DA6_0CFF, // 478 v_cmpx_le_u32 exec, 128, v6 (v_cmpx_gt_u32 exec, 0xffffffc0, v6)
            0x0000_0080,
        ],
    },
    // The reads.
    Code {
        len: 9728,
        fnv: 0x4a91_3b36_d8c4_f41d,
        from: 0x8c8,
        to: 0x8d0,
        every_host: true,
        words: &[
            0xD746_0009, // 8c8 v_lshl_add_u32 v9, v7, 4, v8 (3): the pixel's own entry
            0x0421_0907,
        ],
    },
    Code {
        len: 9728,
        fnv: 0x4a91_3b36_d8c4_f41d,
        from: 0xa48,
        to: 0xa50,
        every_host: true,
        words: &[
            0xD747_001B, // a48 v_add_lshl_u32 v27, v27, v7, 4 (3)
            0x0212_0F1B,
        ],
    },
    Code {
        len: 9728,
        fnv: 0x4a91_3b36_d8c4_f41d,
        from: 0xab0,
        to: 0xab8,
        every_host: true,
        words: &[
            0xD8D8_0D04, // ab0 ds_read_b32 v30, v30 offset:3332 (offset:4)
            0x1E00_001E,
        ],
    },
    Code {
        len: 9728,
        fnv: 0x4a91_3b36_d8c4_f41d,
        from: 0xb6c,
        to: 0xb74,
        every_host: true,
        words: &[
            0xD746_001E, // b6c v_lshl_add_u32 v30, v27, 4, v8 (3)
            0x0421_091B,
        ],
    },
    Code {
        len: 9728,
        fnv: 0x4a91_3b36_d8c4_f41d,
        from: 0xbd0,
        to: 0xbd8,
        every_host: true,
        words: &[
            0xD8D8_0D04, // bd0 ds_read_b32 v30, v30 offset:3332 (offset:4)
            0x1E00_001E,
        ],
    },
    Code {
        len: 9728,
        fnv: 0x4a91_3b36_d8c4_f41d,
        from: 0xc98,
        to: 0xca0,
        every_host: true,
        words: &[
            0xD747_001C, // c98 v_add_lshl_u32 v28, v28, v7, 4 (3)
            0x0212_0F1C,
        ],
    },
    Code {
        len: 9728,
        fnv: 0x4a91_3b36_d8c4_f41d,
        from: 0xd00,
        to: 0xd08,
        every_host: true,
        words: &[
            0xD8D8_0D04, // d00 ds_read_b32 v30, v30 offset:3332 (offset:4)
            0x1E00_001E,
        ],
    },
    Code {
        len: 9728,
        fnv: 0x4a91_3b36_d8c4_f41d,
        from: 0xdd8,
        to: 0xde0,
        every_host: true,
        words: &[
            0x3434_2E84, // dd8 v_lshlrev_b32 v26, 4, v23 (3): column x + s14
            0x3432_3084, // ddc v_lshlrev_b32 v25, 4, v24 (3): column x + 2 * s14
        ],
    },
    Code {
        len: 9728,
        fnv: 0x4a91_3b36_d8c4_f41d,
        from: 0x1008,
        to: 0x100c,
        every_host: true,
        words: &[
            0x343E_3E84, // 1008 v_lshlrev_b32 v31, 4, v31 (3): the column of the position read
        ],
    },
    Code {
        len: 9728,
        fnv: 0x4a91_3b36_d8c4_f41d,
        from: 0x1020,
        to: 0x1028,
        every_host: true,
        words: &[
            0xD8D8_0D04, // 1020 ds_read_b32 v27, v27 offset:3332 (offset:4)
            0x1B00_001B,
        ],
    },
    Code {
        len: 9728,
        fnv: 0x4a91_3b36_d8c4_f41d,
        from: 0x12b8,
        to: 0x12bc,
        every_host: true,
        words: &[
            0x343E_3E84, // 12b8 v_lshlrev_b32 v31, 4, v31 (3): the same in the pass's second half
        ],
    },
    Code {
        len: 9728,
        fnv: 0x4a91_3b36_d8c4_f41d,
        from: 0x12d0,
        to: 0x12d8,
        every_host: true,
        words: &[
            0xD8D8_0D04, // 12d0 ds_read_b32 v27, v27 offset:3332 (offset:4)
            0x1B00_001B,
        ],
    },
    // The reflections' spatial filters, SpatialFilter_Std (63381c3250b287fa) and SpatialFilter
    // (ff6fdf23ce0b9048): where they store a texel's filtered colour when the reflections are
    // traced at the screen's resolution (`global_illumination_quality` ultra), which the console
    // does not do. The two builds have the same head and the same end; the offsets are
    // SpatialFilter_Std's, with SpatialFilter's in brackets.
    //
    // A thread is one reflection texel, `v0, v1` (0x118, 0x124), of a group of 8 x 8: one group
    // for a 16 x 16 tile of the screen at half resolution and, as these builds read the group's
    // number, four at full (`s6` = 1 or 2, 0x50-0x60, from the reflection's width against the
    // screen's; the number is taken apart with it, 0x64-0x124. The tiles the title runs them
    // for at full resolution are another rule's, below). The filter stores two things:
    // - at the texel, `v0, v1`, its hit distance and hit vector (0x14d4 [0x3764]);
    // - at the screen's pixels, its colour (0x13a4-0x14b4 [0x3634-0x3744]): it gathers a word
    //   of each of four pixels at `(v0 + 0.5, v1 + 0.5) / reflection size` (0x23c-0x264), at
    //   half resolution the texel's 2 x 2 pixels, and stores the colour at each of them whose
    //   word is set without its bit 2: at `(2 * v0 + i, 2 * v1 + j)`.
    // CS_TemporalResolve2_Opaque_FrameStatistics (71883e40620a567a, above) loads both: the hit
    // distance and vector at a pixel's texel, `pixel / s46` (its 0x55c), and a texel's colour
    // at `texel * s46 + the texel's sample offset` (its 0x2dc-0x390), which at half resolution
    // is the pixel of the texel's four that was traced. (That the resolve's two are the
    // filter's two is read from what the chain's programs store and load, not from the title's
    // tables of views, which no shader holds: before the resolve, the filters alone store a
    // colour by the screen's pixels; every other store of the opaque reflections' programs is
    // by texels.)
    //
    // At full resolution `s46` is 1, a texel is a pixel, and the resolve loads texel (x, y)'s
    // colour at (x, y), while these builds still store it at `(2 * x + i, 2 * y + j)`. The
    // resolve then takes, for pixel (x, y), the colour filtered for texel (x / 2, y / 2), or,
    // where nothing stored one this frame, what an earlier frame left there. The hit distance
    // and vector it takes are the pixel's own.
    //
    // The rule: `s90`, which neither build writes or reads, is `2 - s6`, 1 at half resolution
    // and 0 at full. It is made where a `s_waitcnt` was (0xcc: after `s6` is read from its
    // lane, 0x60, and before 1 is taken from it, 0xfc; SCC, which `s_sub_i32` sets, is next
    // written at 0xd4 with nothing reading it before; the first branch is at 0x144). The eight
    // shifts and ors of the four stores' coordinates take `s90` where they took 1:
    // `(v << s90) | s90` and `v << s90`. At half resolution that is the title's code. At full
    // resolution each of the four stores is at `(v0, v1)`: the texel's colour is stored at the
    // texel if any of the four gathered words is set without its bit 2. (The four are then the
    // texel's own pixel and three beside it; which three, those after it or those before it,
    // is the sampler's rounding of a coordinate on the pixel's centre, so no one of the four
    // can be taken for the texel's own.)
    //
    // 63381c3250b287fa: `s90`.
    Code {
        len: 5504,
        fnv: 0x5760_82ff_a6c8_171c,
        from: 0xcc,
        to: 0xd0,
        every_host: true,
        words: &[
            0x81DA_0682, // cc s_sub_i32 s90, 2, s6 (s_waitcnt vmcnt(0))
        ],
    },
    // The four stores' coordinates, in the title's order: (0, 1), (1, 1), (1, 0), (0, 0).
    Code {
        len: 5504,
        fnv: 0x5760_82ff_a6c8_171c,
        from: 0x13dc,
        to: 0x13e8,
        every_host: true,
        words: &[
            0xD76F_0008, // 13dc v_lshl_or_b32 v8, v1, s90, s90 (1, 1)
            0x0168_B501,
            0x340E_005A, // 13e4 v_lshlrev_b32 v7, s90, v0 (1)
        ],
    },
    Code {
        len: 5504,
        fnv: 0x5760_82ff_a6c8_171c,
        from: 0x1410,
        to: 0x1420,
        every_host: true,
        words: &[
            0xD76F_0003, // 1410 v_lshl_or_b32 v3, v1, s90, s90 (1, 1)
            0x0168_B501,
            0xD76F_0002, // 1418 v_lshl_or_b32 v2, v0, s90, s90 (1, 1)
            0x0168_B500,
        ],
    },
    Code {
        len: 5504,
        fnv: 0x5760_82ff_a6c8_171c,
        from: 0x145c,
        to: 0x1468,
        every_host: true,
        words: &[
            0x3406_025A, // 145c v_lshlrev_b32 v3, s90, v1 (1)
            0xD76F_0002, // 1460 v_lshl_or_b32 v2, v0, s90, s90 (1, 1)
            0x0168_B500,
        ],
    },
    Code {
        len: 5504,
        fnv: 0x5760_82ff_a6c8_171c,
        from: 0x14a4,
        to: 0x14ac,
        every_host: true,
        words: &[
            0x3406_025A, // 14a4 v_lshlrev_b32 v3, s90, v1 (1)
            0x3404_005A, // 14a8 v_lshlrev_b32 v2, s90, v0 (1)
        ],
    },
    // ff6fdf23ce0b9048: the same.
    Code {
        len: 14336,
        fnv: 0x0af3_8db4_05c5_9ec3,
        from: 0xcc,
        to: 0xd0,
        every_host: true,
        words: &[
            0x81DA_0682, // cc s_sub_i32 s90, 2, s6 (s_waitcnt vmcnt(0))
        ],
    },
    Code {
        len: 14336,
        fnv: 0x0af3_8db4_05c5_9ec3,
        from: 0x366c,
        to: 0x3678,
        every_host: true,
        words: &[
            0xD76F_000C, // 366c v_lshl_or_b32 v12, v1, s90, s90 (1, 1)
            0x0168_B501,
            0x3416_005A, // 3674 v_lshlrev_b32 v11, s90, v0 (1)
        ],
    },
    Code {
        len: 14336,
        fnv: 0x0af3_8db4_05c5_9ec3,
        from: 0x36a0,
        to: 0x36b0,
        every_host: true,
        words: &[
            0xD76F_0003, // 36a0 v_lshl_or_b32 v3, v1, s90, s90 (1, 1)
            0x0168_B501,
            0xD76F_0002, // 36a8 v_lshl_or_b32 v2, v0, s90, s90 (1, 1)
            0x0168_B500,
        ],
    },
    Code {
        len: 14336,
        fnv: 0x0af3_8db4_05c5_9ec3,
        from: 0x36ec,
        to: 0x36f8,
        every_host: true,
        words: &[
            0x3406_025A, // 36ec v_lshlrev_b32 v3, s90, v1 (1)
            0xD76F_0002, // 36f0 v_lshl_or_b32 v2, v0, s90, s90 (1, 1)
            0x0168_B500,
        ],
    },
    Code {
        len: 14336,
        fnv: 0x0af3_8db4_05c5_9ec3,
        from: 0x3734,
        to: 0x373c,
        every_host: true,
        words: &[
            0x3406_025A, // 3734 v_lshlrev_b32 v3, s90, v1 (1)
            0x3404_005A, // 3738 v_lshlrev_b32 v2, s90, v0 (1)
        ],
    },
    // The same two filters: the tiles they are run for when the reflections are traced at the
    // screen's resolution. (Offsets as above: SpatialFilter_Std's, SpatialFilter's in brackets.)
    //
    // CS_Tiling_Generate_Opaque (2cc4c197ee29e291) lists the 16 x 16 tiles of the screen that
    // hold a pixel with reflections, in two forms: a tile's corner in pixels over two, counted
    // once a tile, and its corner in pixels, counted four times a tile. It makes them for the
    // passes that take every tile (its table +0x100 and +0x160, counted at +0x80 +64 and +0:
    // 0x4fc-0x6d0, the first only at half resolution, 0x520-0x52c) and, at either resolution,
    // for each of the tiles' two kinds (LDS[0], 0x474-0x488; 0x73c-0x858: the lists at +0x120
    // and +0x60, counted at +0x140 +0 and +32, and those at +0xa0 and +0xe0, counted at +64 and
    // +96). A pass that goes by tiles takes a tile's corner from its list as its texels' and
    // its group's number as `tile * s6 * s6 + the group in the tile` (here 0x64-0x124): the
    // first form fits it at half resolution, the second at full.
    //
    // The list and the count are the title's to give. At full resolution it gives every other
    // such pass of the reflections the second form, and these two the first, as at half. (A
    // diagnostics capture of a frame at `global_illumination_quality` high and of one at ultra,
    // 2656 x 1104, names each pass's views and the address of its dispatch's arguments. At
    // ultra the prepass, the budget, the ray bins and the resolve have the tiling's +0x160 list
    // and the count at +0x80 +0, the shader bins the count at +32, the alpha chain's passes
    // their tiling's likewise; SpatialFilter_Std and SpatialFilter have the lists at +0x120 and
    // +0x60 and the counts at +0x140 +0 and +32, at ultra as at high. No pass has the lists at
    // +0xa0 and +0xe0.) At full resolution a filter then runs a quarter of the groups its
    // tiles take, for the first quarter of its list, and a group filters 8 x 8 texels of the
    // 16 x 16 at half of its tile's place. A texel with reflections has its colour stored in
    // a frame that lists, in that quarter, a tile at twice the texel's place, and keeps an
    // earlier frame's in every other: no other program stores the colour of a pixel with
    // reflections (34fb51b8a0312e82, before the filters, stores that of a pixel without, its
    // 0x11ec-0x1750: by bit 2 of the word the filters gather). The texels of the screen's
    // right and lower halves are never filtered. On the screen: a reflection stays as it was
    // until something with reflections is at twice its place.
    //
    // The rule: a group is one tile at either resolution, as the title lists and counts them,
    // and at full resolution a thread filters four texels, one of each 8 x 8 of the tile, in
    // four passes of the program. Registers neither build names hold what a pass needs of the
    // one before: `s91` the pass; `s92` the group's number (`s10`, which the title's head
    // also uses as scratch, 0x9c, and the body loads over, 0x148); `s93` the passes,
    // `s6 * s6`; `s[94:95]` EXEC as the program is entered; `s96` the title's `s4` (`s5` is 0
    // from the head on, and the body loads over both).
    // - 0x0-0x18: the head's three moves (the title's 0x1c-0x24), then those registers. (The 28
    //   bytes before 0x1c were two `v_nop` of three words and an `s_inst_prefetch`.)
    // - 0x28-0x60, the title's, starts a pass: the constants, and `s6`.
    // - 0x64-0x6c: `s93`; the tile, `s9`, is the group's number. (The title's division of the
    //   number by `s6 * s6`, 0x64-0xbc, is gone; at half resolution its quotient was the number.)
    // - 0x70-0x94, jumped over on the way in and reached from the program's two ends (0x29c
    //   [0x2a8], where no pixel of the group's texels has reflections, and 0x14dc [0x376c]:
    //   each an `s_endpgm` in the title's code): the next pass, or the end. For a pass EXEC is
    //   the entry's again, `v0, v1` are the thread's place in its group again (`& 7`, with
    //   EXEC restored first: they hold the texel from 0x118 and 0x124, nothing else writes
    //   them, and a group's first texel is a multiple of 8 on both axes) and `s4, s5` are
    //   the head's.
    // - 0xf0-0xfc: the group in the tile, `s0`, is the pass, where the title had the
    //   division's remainder, and the tile's corner, `s3, s2`, is shifted left by `s6 - 1`
    //   (the title's `s6 - 1`, moved up from 0xfc): by 1 at full resolution, to texels.
    // At half resolution `s93` is 1 and the shift 0: one pass, the title's code. A pass reads
    // nothing an earlier one wrote but the registers above and the table's address, `s[64:65]`
    // [`s[76:77]`], which only the head writes: the title's code, one pass, reads no register
    // it has not written but its inputs (`s4`, `s5`, `s10`, `v0`, `v1`), and the two reads of
    // a lane's value for the wave (0x60, 0xd0) are of values every lane and every pass has
    // alike. With the list in the second form and its count the rule would be wrong: the
    // title gives these two programs that at neither setting.
    //
    // 63381c3250b287fa.
    Code {
        len: 5504,
        fnv: 0x5760_82ff_a6c8_171c,
        from: 0x0,
        to: 0x28,
        every_host: true,
        words: &[
            0xBEC0_0305, // 0 s_mov_b32 s64, s5 (the title's 0x1c)
            0xBE85_0380, // 4 s_mov_b32 s5, 0 (0x20)
            0xBEC1_0380, // 8 s_mov_b32 s65, 0 (0x24)
            0xBEE0_0304, // c s_mov_b32 s96, s4
            0xBEDE_047E, // 10 s_mov_b64 s[94:95], exec
            0xBEDC_030A, // 14 s_mov_b32 s92, s10: the group
            0xBEDB_0380, // 18 s_mov_b32 s91, 0: the pass
        ],
    },
    // The tile and the passes; then, jumped over, what follows a pass.
    Code {
        len: 5504,
        fnv: 0x5760_82ff_a6c8_171c,
        from: 0x64,
        to: 0xc0,
        every_host: true,
        words: &[
            0x935D_0606, // 64 s_mul_i32 s93, s6, s6: the passes, 1 or 4
            0xBE89_035C, // 68 s_mov_b32 s9, s92: the tile is the group
            0xBF82_0014, // 6c s_branch 0xc0
            0x815B_815B, // 70 s_add_i32 s91, s91, 1
            0xBF0A_5D5B, // 74 s_cmp_lt_u32 s91, s93
            0xBF84_0006, // 78 s_cbranch_scc0 0x94
            0xBEFE_045E, // 7c s_mov_b64 exec, s[94:95]
            0x3600_0087, // 80 v_and_b32 v0, 7, v0: the thread in its group again
            0x3602_0287, // 84 v_and_b32 v1, 7, v1
            0xBE84_0360, // 88 s_mov_b32 s4, s96
            0xBE85_0380, // 8c s_mov_b32 s5, 0
            0xBF82_FFE5, // 90 s_branch 0x28
            0xBF81_0000, // 94 s_endpgm
        ],
    },
    // The group in the tile is the pass, and the tile's corner is in texels.
    Code {
        len: 5504,
        fnv: 0x5760_82ff_a6c8_171c,
        from: 0xf0,
        to: 0x100,
        every_host: true,
        words: &[
            0xBE80_035B, // f0 s_mov_b32 s0, s91
            0x8106_C106, // f4 s_add_i32 s6, s6, -1 (the title's 0xfc)
            0x8F03_0603, // f8 s_lshl_b32 s3, s3, s6: x
            0x8F02_0602, // fc s_lshl_b32 s2, s2, s6: y
        ],
    },
    // The program's two ends.
    Code {
        len: 5504,
        fnv: 0x5760_82ff_a6c8_171c,
        from: 0x29c,
        to: 0x2a0,
        every_host: true,
        words: &[
            0xBF82_FF74, // 29c s_branch 0x70 (s_endpgm)
        ],
    },
    Code {
        len: 5504,
        fnv: 0x5760_82ff_a6c8_171c,
        from: 0x14dc,
        to: 0x14e0,
        every_host: true,
        words: &[
            0xBF82_FAE4, // 14dc s_branch 0x70 (s_endpgm)
        ],
    },
    // ff6fdf23ce0b9048: the same, its table's address in `s[76:77]`.
    Code {
        len: 14336,
        fnv: 0x0af3_8db4_05c5_9ec3,
        from: 0x0,
        to: 0x28,
        every_host: true,
        words: &[
            0xBECC_0305, // 0 s_mov_b32 s76, s5 (the title's 0x1c)
            0xBE85_0380, // 4 s_mov_b32 s5, 0 (0x20)
            0xBECD_0380, // 8 s_mov_b32 s77, 0 (0x24)
            0xBEE0_0304, // c s_mov_b32 s96, s4
            0xBEDE_047E, // 10 s_mov_b64 s[94:95], exec
            0xBEDC_030A, // 14 s_mov_b32 s92, s10: the group
            0xBEDB_0380, // 18 s_mov_b32 s91, 0: the pass
        ],
    },
    // The tile and the passes; then, jumped over, what follows a pass.
    Code {
        len: 14336,
        fnv: 0x0af3_8db4_05c5_9ec3,
        from: 0x64,
        to: 0xc0,
        every_host: true,
        words: &[
            0x935D_0606, // 64 s_mul_i32 s93, s6, s6: the passes, 1 or 4
            0xBE89_035C, // 68 s_mov_b32 s9, s92: the tile is the group
            0xBF82_0014, // 6c s_branch 0xc0
            0x815B_815B, // 70 s_add_i32 s91, s91, 1
            0xBF0A_5D5B, // 74 s_cmp_lt_u32 s91, s93
            0xBF84_0006, // 78 s_cbranch_scc0 0x94
            0xBEFE_045E, // 7c s_mov_b64 exec, s[94:95]
            0x3600_0087, // 80 v_and_b32 v0, 7, v0: the thread in its group again
            0x3602_0287, // 84 v_and_b32 v1, 7, v1
            0xBE84_0360, // 88 s_mov_b32 s4, s96
            0xBE85_0380, // 8c s_mov_b32 s5, 0
            0xBF82_FFE5, // 90 s_branch 0x28
            0xBF81_0000, // 94 s_endpgm
        ],
    },
    // The group in the tile is the pass, and the tile's corner is in texels.
    Code {
        len: 14336,
        fnv: 0x0af3_8db4_05c5_9ec3,
        from: 0xf0,
        to: 0x100,
        every_host: true,
        words: &[
            0xBE80_035B, // f0 s_mov_b32 s0, s91
            0x8106_C106, // f4 s_add_i32 s6, s6, -1 (the title's 0xfc)
            0x8F03_0603, // f8 s_lshl_b32 s3, s3, s6: x
            0x8F02_0602, // fc s_lshl_b32 s2, s2, s6: y
        ],
    },
    // The program's two ends.
    Code {
        len: 14336,
        fnv: 0x0af3_8db4_05c5_9ec3,
        from: 0x2a8,
        to: 0x2ac,
        every_host: true,
        words: &[
            0xBF82_FF71, // 2a8 s_branch 0x70 (s_endpgm)
        ],
    },
    Code {
        len: 14336,
        fnv: 0x0af3_8db4_05c5_9ec3,
        from: 0x376c,
        to: 0x3770,
        every_host: true,
        words: &[
            0xBF82_F240, // 376c s_branch 0x70 (s_endpgm)
        ],
    },
    // CS_DefragHeap_ComputeRelocations: thread groups of 128, two console waves, LDS.
    //
    // What the program does, between its `s_barrier`s (LDS offsets in bytes):
    //   0x000-0x0b0  thread 0 zeroes LDS[0], [4], [8] and copies six constants to [12]..[32].
    //   0x0b4-0x5e4  the scan. Threads 0..63 (`v_cmpx_gt_u32 64, v0` at 0xcc: console wave 0)
    //                walk the heap's blocks up from the first (LDS[20]) and list the free ones
    //                of two units or more: tag word to LDS[0x2024 + 4n], footer offset to
    //                LDS[0x3024 + 4n], count in LDS[4]. Threads 64..127 (the other lanes, 0x34c:
    //                wave 1) walk down from the last block's footer (LDS[16]) and list the used
    //                ones: tag word to LDS[0x24 + 4n], header offset to LDS[0x1024 + 4n], count
    //                in LDS[0].
    //   0x5e8-0x618  thread 0 clamps both counts to the lists' capacity (LDS[12]).
    //   0x61c-0x8f4  every thread t takes the used blocks t, t + 128, ... and looks for room in
    //                the free blocks in list order, claiming it with `ds_cmpst_rtn_b32` on the
    //                free block's word (retried until it holds or the room is gone); a block
    //                that found room takes a slot of the output with `ds_add_rtn_u32` on LDS[8].
    //   0x8f8-0xa68  per thread: the lists' tags written back to the heap.
    //   0xa6c-       thread 0 writes (LDS[8], 1, 1), the number of moves, to a buffer of its
    //                own (by its shape the arguments of a later dispatch).
    //
    // What the two console waves of a group share through LDS. In the scan: nothing but the
    // constants thread 0 wrote before the first barrier. Wave 0 reads and writes LDS[4] and the
    // lists at 0x2024 and 0x3024 only; wave 1 LDS[0] and the lists at 0x24 and 0x1024 only.
    // After the barrier at 0x5e4 they share everything, and the code is written for that: the
    // counts and the lists are only read (0x624-0x6cc, 0x8cc, 0x900-0xa28) except the free
    // blocks' words, which change by compare-and-store alone (0x7a4), and LDS[8], by atomic
    // add alone (0x898). No lane relies on what another lane of its wave did an instruction
    // earlier, so from 0x5e4 on the program is right a lane at a time, as every multi-wave
    // program with LDS is translated; the order in which threads win a free block or an output
    // slot is as open on the console (its two waves race) as on the host.
    //
    // The scan is the part that needs a wave of 64, and no exchange between host waves can
    // give it one: the two console waves run different loops for different numbers of rounds,
    // so a group barrier inside either would wait for threads that never come. But the scan is
    // a serial walk that the console only spreads over a wave. Each round takes the next 64
    // blocks: lane i walks i blocks on from the round's first (0x15c-0x1d0, the loop that ends
    // for a lane when `s21 >= v0`) and holds block i, or -1 once the walk passes the heap's
    // end (0x154, 0x1c8); the lanes whose block qualifies (0x214-0x234) take the list slots
    // LDS[4] + `v_mbcnt` (0x24c-0x26c) and store while the slot is below the capacity
    // (0x274-0x288); lane 63 adds `s_bcnt1_i32_b64` of them to LDS[4] (0x2b4-0x2c4) and, if
    // it held a block, the list is not full and the heap not at its end, steps to block 64
    // (0x2d8-0x31c), which `v_readlane_b32 ..., 63` hands the next round as its first
    // (0x32c-0x348). So block n of the walk is lane n % 64 of round n / 64, its list slot is
    // the number of qualifying blocks before it, and the walk goes on, round by round, to the
    // heap's end or to the first round's end at which the count has reached the capacity
    // (blocks that qualify past the capacity are counted and not stored; the clamp at 0x5e8
    // takes the count back). Wave 1's scan (0x34c-0x5d8) is the same downwards with `v0 - 64`
    // for the lane, a signed compare against the first block (0x3f4, 0x468, 0x578) and "used"
    // (0x4b8) for the test.
    //
    // The replacement is that walk, done once by one lane for each console wave (thread 0
    // for wave 0, thread 64 for wave 1; all other threads skip it): the same blocks' tags
    // loaded (each once, where the console's lanes load it up to 64 times over) and no
    // other dword of the heap, the same words to the same LDS dwords, the same final counts.
    // It keeps the console's rounds (an inner loop of 64, an outer one), so no loop runs
    // more often than the console's, which matters where the translation cuts loops short
    // (`lower::LOOP_LIMIT`). It has no cross-lane instruction, and it is itself valid console
    // code with the same result. Registers: it writes v5..v12 and s2, s3, which the code after
    // 0x5dc sets before reading (the console's scan leaves v2, v5..v11, v14, v15 and
    // s2..s7, s14, s18..s25 behind as scratch too); it reads v0, v4, v24, v25 and the heap's
    // descriptor (s8..s11) and touches no other register.
    //
    // Checked outside the translator by interpreting both codes, the console's in waves of 64
    // and the replacement a lane at a time, on well-formed and on arbitrary heaps: LDS after
    // the scan and the heap dwords read are identical, and so are the program's final outputs
    // wherever the order of the atomics is fixed.
    // The program 02384a60fda6f2d0 (the first 16 hex digits of its container's BLAKE3).
    Code {
        len: 2880,
        fnv: 0xbb0a_7864_d480_5479,
        from: 0xcc,
        to: 0x5dc,
        every_host: false,
        words: DEFRAG_SCAN,
    },
    // The same program in another build, 22338086ea4c5364: 2880 bytes too, and outside
    // 0xcc..0x5dc its instruction words are those of 02384a60fda6f2d0 but for the payloads of the
    // two `v_nop`s at 0x0 and 0xc. Inside, the compiler ordered independent instructions
    // otherwise: the moves at 0x130/0x138, 0x208/0x20c and 0x3d4/0x3d8 swapped, the operands of
    // `s_and_b64` at 0x230 commuted. So what the replacement reads (v0, v4, v24, v25, s8..s11,
    // set before 0xcc) and what the code after 0x5dc reads of it are the same.
    Code {
        len: 2880,
        fnv: 0xd18d_1f34_9527_02ae,
        from: 0xcc,
        to: 0x5dc,
        every_host: false,
        words: DEFRAG_SCAN,
    },
    // CalcChunkOffsets (the tessellation's compute pass): the mesh dispatch record it writes.
    //
    // A mesh dispatch of the console has one dimension. Its indirect signature is a single
    // mesh argument of 12 bytes (the title's descriptor at 0x1424794E8), its direct call is
    // always (x, 1, 1) (`gctx_dispatch_mesh` 0x14555E640), and the console's mesh programs
    // read the group's x alone: a record means x groups whatever its second and third
    // dwords hold. On the host the same 12 bytes are the three counts of `DispatchMesh`, and
    // the dispatch runs x * y * z groups. The host reads the record itself, so the rule
    // "x groups" can be kept only where a record is written. Every writer of mesh records
    // stores (x, 1, 1) (the batch cull's InitArgs; the frame heap's defaults, the title's
    // constant at 0x14615D5E0) but this program: at 0x24c it stores v[4:7] = (the groups of
    // the three chunk sizes summed at 0x224, 0, 0, 0), the record
    // `pass_meshlet_tess_draw_groups_q` 0x14325B330 executes, which on the host is a dispatch
    // of x * 0 * 0 groups: every tessellated draw empty.
    //
    // The replacement stores (x, 1, 1, 0): the two moves of 0 into v5 and v6 at 0x1c4 and
    // 0x1c8 become moves of 1. Nothing reads v5 or v6 between them and the store at 0x24c
    // (the stores at 0x230-0x240 take v[14:17], v[0:3] and v[10:13]), and v7, the record's
    // fourth dword, stays 0. On the console the code is as valid and draws the same.
    // The program 792af18f4ca4c474 (the first 16 hex digits of its container's BLAKE3).
    Code {
        len: 768,
        fnv: 0x89a2_528d_b866_59d0,
        from: 0x1c4,
        to: 0x1cc,
        every_host: true,
        words: &[
            0x7E0A_0281, // 1c4 v_mov_b32 v5, 1
            0x7E0C_0281, // 1c8 v_mov_b32 v6, 1
        ],
    },
    // PS_PedTexturedCutOutTint_Zero, ten builds: the console's lowering of rasterizer-ordered
    // views (primitive-ordered pixel shading). Their stage word SPI_SHADER_PGM_RSRC2_PS (stage
    // data +0x128) has LOAD_COLLISION_WAVEID (bit 25) set, the only ten of the title's pixel
    // programs with it, so the hardware loads the collision wave id into s18, the register
    // after the user registers. The stretch (`POPS_NOTHING_TO_WAIT_FOR`, at 0x2d3c in the
    // builds of 12,544 bytes of code and at 0x2f94 in those of 13,120; the same words in all
    // ten) decodes it: bits 28-29 the packer, written to HW_REG_POPS_PACKER (+0x50); bits 0-9
    // the wave's own id; bits 16-25 the newest earlier wave that covers a pixel of this one;
    // bit 31 whether there is one. With bit 31 clear, s[0:1] = EXEC (+0x54) and the branch at
    // +0x80 skips the wait; else, unless the newest overlapped wave has already gone, the wave
    // sleeps at +0x84 and reads src_pops_exiting_wave_id (operand 239) until it has. Behind
    // the stretch the program reads and writes three UAVs at the pixel (the images of the
    // table at 0x1de0, 0x1e00, 0x1e60: loads with glc dlc, stores with glc) and sends
    // MSG_ORDERED_PS_DONE.
    //
    // The host has neither value, and the translator refuses both. The replacement decodes
    // the collision wave id 1 (wave 1, packer 0, nothing overlapping: bit 31 clear) and reads
    // 1 for the exiting wave. For a wave that has nothing to wait for, that is the title's own
    // path: s[0:1] = EXEC, the branch skips the wait. What differs is only in values nothing
    // reads behind the stretch: s1, s2, s4, s5, SCC and the packer's field (s[0:1], s[4:5] and
    // VCC are written right after it, s[2:3] before any read on either way on, the fall-through
    // and the branch to the end of the section). The exiting id is 1 and not 0 so that the
    // loop, if it were entered, would leave after one round (1 + !1 = 0xffffffff is above
    // s5 = 0 + !1); with 0 it would never leave.
    //
    // Every wave so runs the section at once, with no wait of its own: the ordering the
    // console's wait gives comes from the three UAVs declared rasterizer ordered
    // (`by_hash::ORDERED_VIEWS`), under which the host orders the accesses of overlapping
    // fragments at one pixel in primitive order.
    // The program 8c5ae9ea0f2158eb (the first 16 hex digits of its container's BLAKE3).
    Code {
        len: 12544,
        fnv: 0xc0b5_fee4_8189_eac6,
        from: 0x2d3c,
        to: 0x2dc8,
        every_host: true,
        words: POPS_NOTHING_TO_WAIT_FOR,
    },
    // The same, a76619e2dcb45652.
    Code {
        len: 12544,
        fnv: 0x0d3d_a701_c314_2bfc,
        from: 0x2d3c,
        to: 0x2dc8,
        every_host: true,
        words: POPS_NOTHING_TO_WAIT_FOR,
    },
    // The same, aafcf40b30b9df18.
    Code {
        len: 12544,
        fnv: 0x9dae_2159_b3ba_f2da,
        from: 0x2d3c,
        to: 0x2dc8,
        every_host: true,
        words: POPS_NOTHING_TO_WAIT_FOR,
    },
    // The same, c1dacd75698a5db8.
    Code {
        len: 12544,
        fnv: 0x360c_f888_fda3_ba53,
        from: 0x2d3c,
        to: 0x2dc8,
        every_host: true,
        words: POPS_NOTHING_TO_WAIT_FOR,
    },
    // The same, c94ff21793ffd81e.
    Code {
        len: 12544,
        fnv: 0xb9e3_5213_7512_6957,
        from: 0x2d3c,
        to: 0x2dc8,
        every_host: true,
        words: POPS_NOTHING_TO_WAIT_FOR,
    },
    // The same, f0296ce9fbe481cb.
    Code {
        len: 12544,
        fnv: 0x6e52_c079_642e_05b6,
        from: 0x2d3c,
        to: 0x2dc8,
        every_host: true,
        words: POPS_NOTHING_TO_WAIT_FOR,
    },
    // The same, 09cee52e3ebbdf51.
    Code {
        len: 13120,
        fnv: 0xafe8_a8de_c021_bf16,
        from: 0x2f94,
        to: 0x3020,
        every_host: true,
        words: POPS_NOTHING_TO_WAIT_FOR,
    },
    // The same, 1b1bee1ab00a82b5.
    Code {
        len: 13120,
        fnv: 0x666d_e27d_4f9d_bbb1,
        from: 0x2f94,
        to: 0x3020,
        every_host: true,
        words: POPS_NOTHING_TO_WAIT_FOR,
    },
    // The same, 5ac9e7769a54e90c.
    Code {
        len: 13120,
        fnv: 0x05f9_7ee1_33cf_94b3,
        from: 0x2f94,
        to: 0x3020,
        every_host: true,
        words: POPS_NOTHING_TO_WAIT_FOR,
    },
    // The same, bb3f113d13bd2788.
    Code {
        len: 13120,
        fnv: 0x3865_f318_9dcb_baa7,
        from: 0x2f94,
        to: 0x3020,
        every_host: true,
        words: POPS_NOTHING_TO_WAIT_FOR,
    },
    // PS_VoxelizeVisiblity: v56 is a park for scalars, lanes 0-4 (`v_writelane_b32` /
    // `v_readlane_b32`, and no other instruction names v56). The lane mask s[34:35] is parked
    // in lanes 3 and 4 at 0xa18/0xa38 and taken back at 0xe44/0xe4c; later, in the block
    // 0x2dac-0x31f0, which only the fall-through enters and leaves (no branch from outside
    // lands in 0x2dfc-0x3188 and none inside leaves it), s59 alone is parked in lane 3
    // (0x2df8) and taken back (0x3184). Where the two ways meet behind that block (0x3378),
    // the translator holds lane 3 as a mask on one edge and an opaque scalar on the other, and
    // refuses the program at 0x1020 ("an opaque lane mask"), though nothing reads lane 3 after
    // 0x3184 (the only later read of v56 is lane 0, at 0x3c6c, and no branch goes back to
    // 0xe44).
    //
    // The replacement parks s59 in lane 5, which no instruction of the program writes or
    // reads: the lane operand of the `v_writelane_b32` at 0x2df8 (its second word, 0x2dfc) and
    // of the `v_readlane_b32` at 0x3184 (0x3188). The write dominates the read and nothing
    // between writes lane 5, so s59 comes back the same, and lane 3 keeps the mask's low word,
    // which nothing reads either. On the console the code is as valid and does the same. The
    // stretch is every word from 0x2df8 to 0x3188 (whole instructions, from the
    // `v_writelane_b32` to the `v_readlane_b32`), the title's but those two.
    // The program 405bfb31f54125ae (the first 16 hex digits of its container's BLAKE3).
    Code {
        len: 17024,
        fnv: 0xa936_ffd2_ae90_59be,
        from: 0x2df8,
        to: 0x318c,
        every_host: true,
        words: &[
                0xD761_0038, // 2df8 v_writelane_b32 v56, s59 (the lane in the next word)
                0x0001_0A3B, // 2dfc the lane of v_writelane_b32 v56, s59 at 0x2df8: 5 (3 in the title's code)
                0xF408_1504, // 2e00 s_load_dwordx4 s[84:87], s[8:9], 0x000060
                0xFA00_0060, // 2e04
                0x812E_FF68, // 2e08 s_add_i32 s46, s104, lit(0x00000850)
                0x0000_0850, // 2e0c
                0xBE80_045E, // 2e10 s_mov_b64 s[0:1], s[94:95]
                0xBF8C_C07F, // 2e14 s_waitcnt lgkmcnt(0)
                0xF430_052A, // 2e18 s_buffer_load_dwordx16 s[20:35], s[84:87], s31
                0x3E00_0000, // 2e1c
                0xF430_0C2A, // 2e20 s_buffer_load_dwordx16 s[48:63], s[84:87], s92
                0xB800_0000, // 2e24
                0xBF8C_C07F, // 2e28 s_waitcnt lgkmcnt(0)
                0x7E10_0218, // 2e2c v_mov_b32 v8, s24
                0x0210_1014, // 2e30 v_cndmask_b32 v8, s20, v8, vcc
                0xD501_0008, // 2e34 v_cndmask_b32 v8, v8, s28, s[2:3]
                0x0008_3908, // 2e38
                0xD501_0008, // 2e3c v_cndmask_b32 v8, v8, s32, s[4:5]
                0x0010_4108, // 2e40
                0xD501_0008, // 2e44 v_cndmask_b32 v8, v8, s48, s[6:7]
                0x0018_6108, // 2e48
                0xF430_092A, // 2e4c s_buffer_load_dwordx16 s[36:51], s[84:87], s46
                0x5C00_0000, // 2e50
                0xD501_0008, // 2e54 v_cndmask_b32 v8, v8, s52, s[18:19]
                0x0048_6908, // 2e58
                0xD501_0008, // 2e5c v_cndmask_b32 v8, v8, s56, s[12:13]
                0x0030_7108, // 2e60
                0xD501_0008, // 2e64 v_cndmask_b32 v8, v8, s60, s[16:17]
                0x0040_7908, // 2e68
                0xF430_0D2A, // 2e6c s_buffer_load_dwordx16 s[52:67], s[84:87], s88
                0xB000_0000, // 2e70
                0xBF8C_C07F, // 2e74 s_waitcnt lgkmcnt(0)
                0xBEC2_047E, // 2e78 s_mov_b64 s[66:67], exec
                0x3412_1084, // 2e7c v_lshlrev_b32 v9, 4, v8
                0x7E10_0238, // 2e80 v_mov_b32 v8, s56
                0x0210_1034, // 2e84 v_cndmask_b32 v8, s52, v8, vcc
                0xD501_0008, // 2e88 v_cndmask_b32 v8, v8, s60, s[2:3]
                0x0008_7908, // 2e8c
                0xD501_0008, // 2e90 v_cndmask_b32 v8, v8, s64, s[4:5]
                0x0010_8108, // 2e94
                0xBEC0_047E, // 2e98 s_mov_b64 s[64:65], exec
                0xD501_0008, // 2e9c v_cndmask_b32 v8, v8, s36, s[6:7]
                0x0018_4908, // 2ea0
                0xD501_0008, // 2ea4 v_cndmask_b32 v8, v8, s40, s[18:19]
                0x0048_5108, // 2ea8
                0xD501_0008, // 2eac v_cndmask_b32 v8, v8, s44, s[12:13]
                0x0030_5908, // 2eb0
                0xD501_0008, // 2eb4 v_cndmask_b32 v8, v8, s48, s[16:17]
                0x0040_6108, // 2eb8
                0x341C_1085, // 2ebc v_lshlrev_b32 v14, 5, v8
                0x7E28_0509, // 2ec0 v_readfirstlane_b32 s20, v9
                0x7DA4_1214, // 2ec4 v_cmpx_eq_u32 exec, s20, v9
                0xBEC4_047E, // 2ec8 s_mov_b64 s[68:69], exec
                0xBEC6_047E, // 2ecc s_mov_b64 s[70:71], exec
                0x7E30_050E, // 2ed0 v_readfirstlane_b32 s24, v14
                0x7DA4_1C18, // 2ed4 v_cmpx_eq_u32 exec, s24, v14
                0xF408_0F07, // 2ed8 s_load_dwordx4 s[60:63], s[14:15], s20
                0x2800_0000, // 2edc
                0xF40C_0D31, // 2ee0 s_load_dwordx8 s[52:59], s[98:99], s24
                0x3000_0000, // 2ee4
                0xBF8C_C07F, // 2ee8 s_waitcnt lgkmcnt(0)
                0xBF80_0000, // 2eec s_nop 0x0000
                0xBF80_0000, // 2ef0 s_nop 0x0000
                0xF080_010A, // 2ef4 image_sample v8, [v28,v29], s[52:59], s[60:63] dim:SQ_RSRC_IMG_2D
                0x01ED_081C, // 2ef8
                0x0000_001D, // 2efc
                0xBEC6_3A46, // 2f00 s_andn2_wrexec_b64 s[70:71], s[70:71]
                0xBF89_FFF2, // 2f04 s_cbranch_execnz label_2ED0
                0xBEFE_0444, // 2f08 s_mov_b64 exec, s[68:69]
                0xBEC2_3A42, // 2f0c s_andn2_wrexec_b64 s[66:67], s[66:67]
                0xBF89_FFEB, // 2f10 s_cbranch_execnz label_2EC0
                0xBEFE_0440, // 2f14 s_mov_b64 exec, s[64:65]
                0xF430_112A, // 2f18 s_buffer_load_dwordx16 s[68:83], s[84:87], s88
                0xB000_0000, // 2f1c
                0x7E12_0219, // 2f20 v_mov_b32 v9, s25
                0xF430_0D2A, // 2f24 s_buffer_load_dwordx16 s[52:67], s[84:87], s92
                0xB800_0000, // 2f28
                0xBE98_047E, // 2f2c s_mov_b64 s[24:25], exec
                0x0212_1215, // 2f30 v_cndmask_b32 v9, s21, v9, vcc
                0xBE94_047E, // 2f34 s_mov_b64 s[20:21], exec
                0xD501_0009, // 2f38 v_cndmask_b32 v9, v9, s29, s[2:3]
                0x0008_3B09, // 2f3c
                0xD501_0009, // 2f40 v_cndmask_b32 v9, v9, s33, s[4:5]
                0x0010_4309, // 2f44
                0xBF8C_C07F, // 2f48 s_waitcnt lgkmcnt(0)
                0x7E1C_0249, // 2f4c v_mov_b32 v14, s73
                0xD501_0009, // 2f50 v_cndmask_b32 v9, v9, s53, s[6:7]
                0x0018_6B09, // 2f54
                0x021C_1C45, // 2f58 v_cndmask_b32 v14, s69, v14, vcc
                0xD501_0009, // 2f5c v_cndmask_b32 v9, v9, s57, s[18:19]
                0x0048_7309, // 2f60
                0xD501_000E, // 2f64 v_cndmask_b32 v14, v14, s77, s[2:3]
                0x0008_9B0E, // 2f68
                0xD501_0009, // 2f6c v_cndmask_b32 v9, v9, s61, s[12:13]
                0x0030_7B09, // 2f70
                0xD501_000E, // 2f74 v_cndmask_b32 v14, v14, s81, s[4:5]
                0x0010_A30E, // 2f78
                0xD501_0009, // 2f7c v_cndmask_b32 v9, v9, s65, s[16:17]
                0x0040_8309, // 2f80
                0xD501_000E, // 2f84 v_cndmask_b32 v14, v14, s37, s[6:7]
                0x0018_4B0E, // 2f88
                0xD501_000E, // 2f8c v_cndmask_b32 v14, v14, s41, s[18:19]
                0x0048_530E, // 2f90
                0xD501_000E, // 2f94 v_cndmask_b32 v14, v14, s45, s[12:13]
                0x0030_5B0E, // 2f98
                0xD501_000F, // 2f9c v_cndmask_b32 v15, v14, s49, s[16:17]
                0x0040_630E, // 2fa0
                0x341C_1284, // 2fa4 v_lshlrev_b32 v14, 4, v9
                0x341E_1E85, // 2fa8 v_lshlrev_b32 v15, 5, v15
                0xBF80_0000, // 2fac s_nop 0x0000
                0x7E38_050E, // 2fb0 v_readfirstlane_b32 s28, v14
                0x7DA4_1C1C, // 2fb4 v_cmpx_eq_u32 exec, s28, v14
                0xF408_0F07, // 2fb8 s_load_dwordx4 s[60:63], s[14:15], s28
                0x3800_0000, // 2fbc
                0xBE9C_047E, // 2fc0 s_mov_b64 s[28:29], exec
                0xBEA0_047E, // 2fc4 s_mov_b64 s[32:33], exec
                0x7E48_050F, // 2fc8 v_readfirstlane_b32 s36, v15
                0x7DA4_1E24, // 2fcc v_cmpx_eq_u32 exec, s36, v15
                0xF40C_0D31, // 2fd0 s_load_dwordx8 s[52:59], s[98:99], s36
                0x4800_0000, // 2fd4
                0xBF8C_C07F, // 2fd8 s_waitcnt lgkmcnt(0)
                0xBF80_0000, // 2fdc s_nop 0x0000
                0xBF80_0000, // 2fe0 s_nop 0x0000
                0xBF80_0000, // 2fe4 s_nop 0x0000
                0xF080_010A, // 2fe8 image_sample v9, [v26,v27], s[52:59], s[60:63] dim:SQ_RSRC_IMG_2D
                0x01ED_091A, // 2fec
                0x0000_001B, // 2ff0
                0xBEA0_3A20, // 2ff4 s_andn2_wrexec_b64 s[32:33], s[32:33]
                0xBF89_FFF3, // 2ff8 s_cbranch_execnz label_2FC8
                0xBF80_0000, // 2ffc s_nop 0x0000
                0xBEFE_041C, // 3000 s_mov_b64 exec, s[28:29]
                0xBE98_3A18, // 3004 s_andn2_wrexec_b64 s[24:25], s[24:25]
                0xBF89_FFE9, // 3008 s_cbranch_execnz label_2FB0
                0xBEFE_0414, // 300c s_mov_b64 exec, s[20:21]
                0xF430_112A, // 3010 s_buffer_load_dwordx16 s[68:83], s[84:87], s88
                0xB000_0000, // 3014
                0x7E1C_021A, // 3018 v_mov_b32 v14, s26
                0xF430_0D2A, // 301c s_buffer_load_dwordx16 s[52:67], s[84:87], s92
                0xB800_0000, // 3020
                0xBE94_047E, // 3024 s_mov_b64 s[20:21], exec
                0xBE98_047E, // 3028 s_mov_b64 s[24:25], exec
                0x021C_1C16, // 302c v_cndmask_b32 v14, s22, v14, vcc
                0xD501_000E, // 3030 v_cndmask_b32 v14, v14, s30, s[2:3]
                0x0008_3D0E, // 3034
                0xD501_000E, // 3038 v_cndmask_b32 v14, v14, s34, s[4:5]
                0x0010_450E, // 303c
                0xBF8C_C07F, // 3040 s_waitcnt lgkmcnt(0)
                0x7E1E_024A, // 3044 v_mov_b32 v15, s74
                0xD501_000E, // 3048 v_cndmask_b32 v14, v14, s54, s[6:7]
                0x0018_6D0E, // 304c
                0x021E_1E46, // 3050 v_cndmask_b32 v15, s70, v15, vcc
                0xD501_000E, // 3054 v_cndmask_b32 v14, v14, s58, s[18:19]
                0x0048_750E, // 3058
                0xD501_000F, // 305c v_cndmask_b32 v15, v15, s78, s[2:3]
                0x0008_9D0F, // 3060
                0xD501_000E, // 3064 v_cndmask_b32 v14, v14, s62, s[12:13]
                0x0030_7D0E, // 3068
                0xD501_000F, // 306c v_cndmask_b32 v15, v15, s82, s[4:5]
                0x0010_A50F, // 3070
                0xD501_000E, // 3074 v_cndmask_b32 v14, v14, s66, s[16:17]
                0x0040_850E, // 3078
                0xD501_000F, // 307c v_cndmask_b32 v15, v15, s38, s[6:7]
                0x0018_4D0F, // 3080
                0xD501_000F, // 3084 v_cndmask_b32 v15, v15, s42, s[18:19]
                0x0048_550F, // 3088
                0xD501_000F, // 308c v_cndmask_b32 v15, v15, s46, s[12:13]
                0x0030_5D0F, // 3090
                0xD501_0010, // 3094 v_cndmask_b32 v16, v15, s50, s[16:17]
                0x0040_650F, // 3098
                0x341E_1C84, // 309c v_lshlrev_b32 v15, 4, v14
                0x3420_2085, // 30a0 v_lshlrev_b32 v16, 5, v16
                0xBF80_0000, // 30a4 s_nop 0x0000
                0x7E2C_050F, // 30a8 v_readfirstlane_b32 s22, v15
                0x7DA4_1E16, // 30ac v_cmpx_eq_u32 exec, s22, v15
                0xF408_1707, // 30b0 s_load_dwordx4 s[92:95], s[14:15], s22
                0x2C00_0000, // 30b4
                0xBE9C_047E, // 30b8 s_mov_b64 s[28:29], exec
                0xBEA0_047E, // 30bc s_mov_b64 s[32:33], exec
                0x7E2C_0510, // 30c0 v_readfirstlane_b32 s22, v16
                0x7DA4_2016, // 30c4 v_cmpx_eq_u32 exec, s22, v16
                0xF40C_1531, // 30c8 s_load_dwordx8 s[84:91], s[98:99], s22
                0x2C00_0000, // 30cc
                0xBF8C_C07F, // 30d0 s_waitcnt lgkmcnt(0)
                0xBF80_0000, // 30d4 s_nop 0x0000
                0xBF80_0000, // 30d8 s_nop 0x0000
                0xBF80_0000, // 30dc s_nop 0x0000
                0xF080_0108, // 30e0 image_sample v14, v[12:13], s[84:91], s[92:95] dim:SQ_RSRC_IMG_2D
                0x02F5_0E0C, // 30e4
                0xBEA0_3A20, // 30e8 s_andn2_wrexec_b64 s[32:33], s[32:33]
                0xBF89_FFF4, // 30ec s_cbranch_execnz label_30C0
                0xBEFE_041C, // 30f0 s_mov_b64 exec, s[28:29]
                0xBE98_3A18, // 30f4 s_andn2_wrexec_b64 s[24:25], s[24:25]
                0xBF89_FFEB, // 30f8 s_cbranch_execnz label_30A8
                0xBEFE_0414, // 30fc s_mov_b64 exec, s[20:21]
                0x7E18_021B, // 3100 v_mov_b32 v12, s27
                0x7E1A_024B, // 3104 v_mov_b32 v13, s75
                0xBEDE_0400, // 3108 s_mov_b64 s[94:95], s[0:1]
                0x0218_1817, // 310c v_cndmask_b32 v12, s23, v12, vcc
                0x021A_1A47, // 3110 v_cndmask_b32 v13, s71, v13, vcc
                0xD501_000C, // 3114 v_cndmask_b32 v12, v12, s31, s[2:3]
                0x0008_3F0C, // 3118
                0xD501_000D, // 311c v_cndmask_b32 v13, v13, s79, s[2:3]
                0x0008_9F0D, // 3120
                0xBE82_047E, // 3124 s_mov_b64 s[2:3], exec
                0xD501_000C, // 3128 v_cndmask_b32 v12, v12, s35, s[4:5]
                0x0010_470C, // 312c
                0xD501_000D, // 3130 v_cndmask_b32 v13, v13, s83, s[4:5]
                0x0010_A70D, // 3134
                0xD501_000C, // 3138 v_cndmask_b32 v12, v12, s55, s[6:7]
                0x0018_6F0C, // 313c
                0xD501_000D, // 3140 v_cndmask_b32 v13, v13, s39, s[6:7]
                0x0018_4F0D, // 3144
                0xD501_000C, // 3148 v_cndmask_b32 v12, v12, s59, s[18:19]
                0x0048_770C, // 314c
                0xD501_000D, // 3150 v_cndmask_b32 v13, v13, s43, s[18:19]
                0x0048_570D, // 3154
                0xD501_000C, // 3158 v_cndmask_b32 v12, v12, s63, s[12:13]
                0x0030_7F0C, // 315c
                0xD501_000D, // 3160 v_cndmask_b32 v13, v13, s47, s[12:13]
                0x0030_5F0D, // 3164
                0xBE8C_047E, // 3168 s_mov_b64 s[12:13], exec
                0xD501_000C, // 316c v_cndmask_b32 v12, v12, s67, s[16:17]
                0x0040_870C, // 3170
                0xD501_000F, // 3174 v_cndmask_b32 v15, v13, s51, s[16:17]
                0x0040_670D, // 3178
                0x341A_1884, // 317c v_lshlrev_b32 v13, 4, v12
                0x341E_1E85, // 3180 v_lshlrev_b32 v15, 5, v15
                0xD760_003B, // 3184 v_readlane_b32 s59, v56, 5 (3 in the title's code)
                0x0001_0B38, // 3188
        ],
    },
    // CS_TV_Tiled (transmission volumetrics for water): thread groups of 8x8, one console
    // wave; v0, v1 the thread's x and y in the tile. The lanes taken out of EXEC on the way in
    // (outside the image at 0x94; the dry pixels at 0x128, by the test of the two gathers at
    // 0x118 with s6, which store nothing; and at 0x1f0 the lanes whose four texels picked at
    // 0x130-0x148 are all zero, which have stored their defaults at 0x1d4-0x1e4) are never put
    // back but for the wave sums of 0x570-0x6f0, which touch no LDS; each of those
    // `s_cbranch_execz` goes to the `s_endpgm` at 0x3834. So
    // from 0x1f0 (`s_andn2_b64 exec`) EXEC holds the tile's water lanes, or a part of them, at
    // every LDS access below. The tile's shared words: at 0x21c-0x238 thread 0 alone
    // (`v_or_b32 v19, v1, v0`, `v_cmpx_eq_u32 exec, 0, v19` at 0x224, EXEC put back from
    // s[10:11] at 0x238) writes LDS[0] = 0 and LDS[4] = -1 (`ds_write2_b32` at 0x230): the
    // identities of the `ds_max_u32` into LDS[0] at 0x440 and the `ds_min_u32` into LDS[4] at
    // 0x408, whose values are the f16 of a depth over the lane's y and x bytes (0x39c,
    // 0x3ec-0x3fc, 0x434-0x43c). The `ds_read2_b32` at 0x4c4 reads both words back, and
    // 0x4fc-0x530 pick the max lane and the min lane by those coordinate bytes. Nothing else
    // in the program touches LDS.
    //
    // When thread 0 of a tile is a dry pixel and other lanes are water, nothing writes the two
    // words: the min, the max and the two lanes picked from them come from whatever the memory
    // held, which on the host is undefined (a group's shared memory starts with no value). The
    // replacement is the `v_cmpx` at 0x224, so that every water lane writes the same two
    // constants to the same two dwords: the title's initial values in every tile that goes on
    // to use them, since EXEC at 0x408, 0x440 and 0x4c4 is a part of EXEC at 0x230. Nothing
    // between 0x224 and 0x238 reads EXEC but the store, v19 and v20 are written again at 0x24c
    // and 0x254 before any read, and the `v_cmpx` writes no other register. Where thread 0 is
    // water the words get the values they got before. On the console the code is as valid and
    // gives the same words.
    // The program 5dc3b25986622949 (the first 16 hex digits of its container's BLAKE3).
    Code {
        len: 14528,
        fnv: 0xdd96_a4a9_16a1_62b7,
        from: 0x224,
        to: 0x228,
        every_host: true,
        words: &[
            0xBF80_0000, // 224 s_nop 0 (v_cmpx_eq_u32 exec, 0, v19 in the title's code)
        ],
    },
    // TV_Tiled_LocalLights 6f225b641c5b0708: the same tile and the same words as
    // CS_TV_Tiled 5dc3b25986622949 above. EXEC holds the water lanes from 0x200
    // (`s_andn2_b64 exec`; the lanes taken out on the way in are put back only for the wave
    // sums of 0x580-0x700, which touch no LDS, and their `s_cbranch_execz` go to the
    // `s_endpgm` at 0x5794); thread 0 alone (`v_cmpx_eq_u32 exec, 0, v19` at 0x238, EXEC put
    // back at 0x24c) writes LDS[0] = 0 and LDS[4] = -1 (0x244); `ds_min_u32` at 0x41c,
    // `ds_max_u32` at 0x454, `ds_read2_b32` at 0x4e4, the lanes picked by the coordinate bytes
    // from 0x520. The replacement is the `v_cmpx` at 0x238, for the same reason; v19 and v20
    // are written again at 0x260 and 0x268.
    Code {
        len: 22592,
        fnv: 0x8ea4_3934_218a_8a8f,
        from: 0x238,
        to: 0x23c,
        every_host: true,
        words: &[
            0xBF80_0000, // 238 s_nop 0 (v_cmpx_eq_u32 exec, 0, v19 in the title's code)
        ],
    },
    // TV_Tiled_LocalLights 6f225b641c5b0708 again (a second stretch of the same code): the loop
    // over the light bits of one word, 0x3038-0x48bc, inside the loop over the words
    // 0x2f50-0x48c4 ([`WHOLE`]). On entry s0 is the word's bits in range (0x301c: the
    // exchanged first-lane read at 0x3018 ANDed with the wave OR at 0x2fe4), and the compiler
    // carries the bits still to visit through a VGPR: `v_mov_b32 v105, s0` (0x3030) or
    // `v_mov_b32 v105, s6` (0x3038, s6 = s89 ^ s88 from 0x48b4) and back with
    // `v_readfirstlane_b32 s88, v105` (0x3040). The loop ends when one bit is left
    // (`s_cmp_eq_u32 s88, s89`, 0x48b8; s89 = 1 << ff1(s88), 0x3048-0x3050), after at most 32
    // rounds. EXEC at 0x3030 and 0x3038 is the lanes of the region at 0x2ea4 (none taken out
    // until 0x3058; 0x48b0 puts back EXEC of 0x3044), never empty there, so the console's s88
    // is s0, then s6: scalars of the wave. On a host of 32-lane waves the read at 0x3040 stands
    // where not every lane runs and is the host wave's own first lane; a host wave with no lane
    // of the region (the other one has them, or the region's lanes skip at 0x3028 when s0 is 0
    // while the others go round) reads a thread whose v105 the v_movs never wrote. Its s88
    // then never changes, and unless that stale number has one bit set the loop goes to the
    // iteration limit and the wave leaves the program before its stores at 0x5774-0x578c.
    // The replacement moves the scalar itself: s_mov_b32 s88, s0 and s88, s6 in place of the
    // two v_movs, and no read at 0x3040. v105 is written again at 0x3054 under the same EXEC
    // before any other read (0x3058; 0x4880 on), so no lane's v105 changes for anything that
    // reads it. On the console the code gives the same s88.
    Code {
        len: 22592,
        fnv: 0x8ea4_3934_218a_8a8f,
        from: 0x3030,
        to: 0x3044,
        every_host: false,
        words: &[
            0xBED8_0300, // 3030 s_mov_b32 s88, s0 (v_mov_b32 v105, s0 in the title's code)
            0xBF82_0002, // 3034 s_branch 2 (to 0x3040, as in the title's code)
            0xBED8_0306, // 3038 s_mov_b32 s88, s6 (v_mov_b32 v105, s6)
            // 303c s_nop 0; 3040 s_nop 0 (v_readfirstlane_b32 s88, v105)
        ],
    },
    // CS_TransmissionVolumetrics 6871d6e4b3ac9a10, the transmission volumetrics for water
    // run over the whole half-size image (8x8 groups, one console wave, group ids x and y
    // from s7 and s8), where CS_TV_Tiled 5dc3b25986622949 runs over a tile list: the title
    // dispatches it directly at ceil(W/8) x ceil(H/8) of the half-size image (140x79 at a
    // render size of 2227x1252). Each lane gathers two depths at 0xc0
    // and 0xc8: table +0x160 (the water depth) and +0x100 (a 1x1 fallback texture in the
    // runs looked at). At 0x100 the lanes whose first gather is all zero branch to 0x108; of them those
    // whose second is all zero too store their defaults at 0x178-0x180 and leave, the rest
    // run the first copy of the body (0x194 to 0x587c); the other lanes, those with water,
    // run the second copy (from 0x5880, EXEC from `s_andn2_b64 exec, s[80:81]`). The two
    // copies are the same code. Each begins as CS_TV_Tiled's tile does: thread 0 alone
    // (`v_or_b32 v20, v1, v0`, `v_cmpx_eq_u32 exec, 0, v20`, EXEC put back from s[14:15]
    // after the store) writes LDS[0] = 0 and LDS[4] = -1 (`ds_write2_b32`, 0x1cc and
    // 0x58c4), the identities of the `ds_min_u32` into LDS[4] (0x3c0, 0x5ac0) and the
    // `ds_max_u32` into LDS[0] (0x414, 0x5b18), and the `ds_read2_b32` (0x4b4, 0x5ba8)
    // reads both back to pick the group's min and max lanes. Nothing else touches LDS.
    //
    // A group whose thread 0 is a dry pixel and whose other lanes are water runs the second
    // copy with nothing having written the two words: the min, the max and the lanes picked
    // come from undefined memory, and the group's texels of the transmission data are
    // wrong (CS_Transmission cad2edef5ecea3ba then finds no weight at its taps and writes
    // black 16x16 blocks of render pixels along the waterline). The replacement is each
    // `v_cmpx`, as for CS_TV_Tiled: every lane of the copy writes the same two constants
    // to the same two dwords before its `ds_min`/`ds_max`, since EXEC at those is a part of
    // EXEC at the store. The first copy has no lanes where the second gather reads a zero
    // texture, so no group runs both copies and inherits words from the other; where thread
    // 0 runs the copy the words are those it wrote before. v19 and v20 are written again
    // before any read (0x1d8 and 0x1e0; 0x5934 and 0x5a88), the `v_cmpx` writes no other
    // register, and nothing between it and the EXEC restore reads EXEC but the store.
    Code {
        len: 44800,
        fnv: 0x19f9_5310_bb6c_3a94,
        from: 0x1c0,
        to: 0x1c4,
        every_host: true,
        words: &[
            0xBF80_0000, // 1c0 s_nop 0 (v_cmpx_eq_u32 exec, 0, v20 in the title's code)
        ],
    },
    // CS_TransmissionVolumetrics 6871d6e4b3ac9a10 again: the second copy's thread 0 store.
    Code {
        len: 44800,
        fnv: 0x19f9_5310_bb6c_3a94,
        from: 0x58b8,
        to: 0x58bc,
        every_host: true,
        words: &[
            0xBF80_0000, // 58b8 s_nop 0 (v_cmpx_eq_u32 exec, 0, v20 in the title's code)
        ],
    },
    // CS_TransmissionVolumetrics_VolumePortalsOnly a10179ab7eda0dc3: the same program with
    // the same two copies and the same words (first copy `v_cmpx_eq_u32 exec, 0, v19` at
    // 0x1c0 before the `ds_write2_b32` at 0x1cc, v19 and v20 written again at 0x1e0 and
    // 0x1e8; second copy from 0x5714, the `v_cmpx` at 0x5728 before the store at 0x5734, v19
    // and v20 written again at 0x5748 and 0x57b8). The replacement is each `v_cmpx`, for the
    // same reason.
    Code {
        len: 44032,
        fnv: 0x3167_8bb5_96b1_579e,
        from: 0x1c0,
        to: 0x1c4,
        every_host: true,
        words: &[
            0xBF80_0000, // 1c0 s_nop 0 (v_cmpx_eq_u32 exec, 0, v19 in the title's code)
        ],
    },
    Code {
        len: 44032,
        fnv: 0x3167_8bb5_96b1_579e,
        from: 0x5728,
        to: 0x572c,
        every_host: true,
        words: &[
            0xBF80_0000, // 5728 s_nop 0 (v_cmpx_eq_u32 exec, 0, v19 in the title's code)
        ],
    },
    // VS_WaterResolveTiled_Variant 24abbd85477b8da6, the vertex program of the four water surface
    // draws (PS_ResolveDeferred_0..3): six vertices for each 128x128 block of the screen, the
    // block the vertex number / 6, two triangles that cover it. The corner comes from bits 1
    // and 0 of the vertex number, after `v_cndmask_b32 v0, v0, v7, vcc` at 0x1d8 adds 2 to it
    // (v7 = v0 + 2 at 0x1a4) for the vertices whose place in the block, v3 = v0 - 6 * block at
    // 0x1c8, is above 2 (`v_cmp_lt_u32 vcc, 2, v3` at 0x1cc): places 0..5 take the corners of
    // vertex numbers 0, 1, 2, 5, 6, 7 of the block's start, and the two triangles cover the
    // block. The translation rebuilds vcc at 0x1cc from the mask tests whose results vcc held
    // before (a chain of i1 selects over the block masks' bits and the user data flags, which
    // reduces to the compare wherever a lane reaches it), and the host runs it as if the compare
    // were false: in PIX's vertex outputs of a capture (frame at 2304x1296, the first of the four
    // draws, 1188 vertices) places 3..5 take the corners of numbers 3, 4, 5, the second triangle
    // of each block crosses the first, and half-blocks along a diagonal are never covered: the
    // water's stencil and colour have diamond and rectangle holes there.
    //
    // The replacement computes the same number without vcc: v3 = ((place + 1) >> 1) & 2 (2 for
    // places 3, 4, 5, 0 for 0, 1, 2) added to v0, with 6 * block as one `v_mul_u32_u24` (the
    // block is below 2^24) in place of the shift and `v_lshl_add_u32`, so that the stretch keeps
    // its length. The other instructions are the title's, in its order but the block product
    // before the second `v_rcp_f32` that reuses v4. vcc and v7 are read nowhere after 0x1d8, and
    // v3 and v4 are written again before any other read (0x1dc and 0x1d0).
    Code {
        len: 704,
        fnv: 0x38bf_6bf8_a176_2414,
        from: 0x1a4,
        to: 0x1dc,
        every_host: true,
        words: &[
            0x7E0A_540F, // 1a4 v_rcp_f32 v5, s15 (the title's at 0x1a8)
            0x7E02_0D01, // 1a8 v_cvt_f32_u32 v1, v1 (0x1ac)
            0x7E04_0D02, // 1ac v_cvt_f32_u32 v2, v2 (0x1b0)
            0x2C06_0682, // 1b0 v_lshrrev_b32 v3, 2, v3 (0x1b4): the block
            0x1608_0686, // 1b4 v_mul_u32_u24 v4, 6, v3 (0x1b8 and 0x1bc: 6 * block)
            0x4C06_0900, // 1b8 v_sub_nc_u32 v3, v0, v4 (0x1c8: the place in the block)
            0x7E08_540E, // 1bc v_rcp_f32 v4, s14 (0x1c4)
            0x4A06_0681, // 1c0 v_add_nc_u32 v3, 1, v3
            0x2C06_0681, // 1c4 v_lshrrev_b32 v3, 1, v3
            0x3606_0682, // 1c8 v_and_b32 v3, 2, v3
            0x4A00_0700, // 1cc v_add_nc_u32 v0, v0, v3 (0x1d8, without vcc and v7)
            0x0E08_08FF, // 1d0 v_mul_legacy_f32 v4, lit(0x43800000), v4 (0x1d0)
            0x4380_0000, // 1d4
            // 1d8 s_nop 0
        ],
    },
    // TV_GenerateTiles (#1aa247ed3653b616), the water's tile lists: dark blocks on the water.
    // Each of its two tile-list allocations (`buffer_atomic_add` of the counter buffer's
    // dwords 0 and 8) elects one lane (`v_cmpx_eq_i32 exec, s14, v6` with s14 the first lane of
    // EXEC), adds the lane count (`s_bcnt1_i32_b64`) and hands each lane base + its rank
    // (`v_readfirstlane_b32` and `v_mbcnt`). On a host of 32-lane waves the lanes of one console
    // wave reach the allocation on different loop passes: a part without the elected lane takes
    // slots another part reserved, so tiles are overwritten and lose their light. Here every
    // lane takes its own slot: no election, an add of 1, and the atomic's own result as its
    // slot (base 0, rank the result). The rest is the title's code; the stretches keep their
    // lengths (an 8-byte `v_mbcnt` becomes `v_mov_b32` and `s_nop`), so no branch moves.
    Code {
        len: 2112,
        fnv: 0x377a_8d97_4fb8_631f,
        from: 0x6c8,
        to: 0x700,
        every_host: false,
        words: &[
            0xBF80_0000, // 6c8 s_nop 0 (v_cmpx_eq_i32 exec, s14, v6: the election)
            0xBF88_0005, // 6cc s_cbranch_execz
            0xBE82_0381, // 6d0 s_mov_b32 s2, 1 (s_bcnt1_i32_b64 s2, s[2:3])
            0x7E0A_0202, // 6d4 v_mov_b32 v5, s2
            0xBF80_0000, // 6d8 s_nop 0
            0xE0C8_4000, // 6dc buffer_atomic_add v5, off, s[36:39], 0 glc (dword 0)
            0x8009_0500, // 6e0
            0xBEFE_040C, // 6e4 s_mov_b64 exec, s[12:13]
            0x7E0C_0280, // 6e8 v_mov_b32 v6, 0 (v_mbcnt_lo_u32_b32 v6, exec_lo, 0)
            0xBF80_0000, // 6ec s_nop 0
            0xBF8C_3F70, // 6f0 s_waitcnt vmcnt(0)
            0xBE82_0380, // 6f4 s_mov_b32 s2, 0 (v_readfirstlane_b32 s2, v5)
            0x7E0A_0305, // 6f8 v_mov_b32 v5, v5 (v_mbcnt_hi_u32_b32 v5, exec_hi, v6)
            // 6fc s_nop 0; 700 v_add_nc_u32 v5, s2, v5: the lane's own slot
        ],
    },
    // TV_GenerateTiles' second allocation (dword 8): see the first.
    Code {
        len: 2112,
        fnv: 0x377a_8d97_4fb8_631f,
        from: 0x72c,
        to: 0x76c,
        every_host: false,
        words: &[
            0xBF80_0000, // 72c s_nop 0 (v_cmpx_eq_i32 exec, s14, v6: the election)
            0xBF88_0005, // 730 s_cbranch_execz
            0xBE82_0381, // 734 s_mov_b32 s2, 1 (s_bcnt1_i32_b64 s2, s[2:3])
            0x7E0A_0202, // 738 v_mov_b32 v5, s2
            0xBF80_0000, // 73c s_nop 0
            0xE0C8_4020, // 740 buffer_atomic_add v5, off, s[36:39], 0 offset:32 glc (dword 8)
            0x8009_0500, // 744
            0xBEFE_040C, // 748 s_mov_b64 exec, s[12:13]
            0xF420_008E, // 74c s_buffer_load_dword s2, s[28:31], 0xbc
            0xFA00_00BC, // 750
            0x7E0C_0280, // 754 v_mov_b32 v6, 0 (v_mbcnt_lo_u32_b32 v6, exec_lo, 0)
            0xBF80_0000, // 758 s_nop 0
            0xBF8C_3F70, // 75c s_waitcnt vmcnt(0)
            0xBE83_0380, // 760 s_mov_b32 s3, 0 (v_readfirstlane_b32 s3, v5)
            0x7E0A_0305, // 764 v_mov_b32 v5, v5 (v_mbcnt_hi_u32_b32 v5, exec_hi, v6)
            // 768 s_nop 0; 76c v_add_nc_u32 v5, s3, v5: the lane's own slot
        ],
    },
    // The shadow-mask atlas of the ray-traced local shadows' constant-cost path (issue #2806):
    // 8x8 tiles of bytes that the tiled lighting (TL_PS_*, e.g. 1cd9bc634417a981) reads as a
    // plain visibility, byte / 255 (or two 4-bit ones), and that the passes of that path write
    // as `min(class, 3) << 6 | round(63 sqrt(v))` and read back the same way. A fully shadowed
    // pixel (class 3, value 0: 0xC0) is then lit at 192/255, so in tiles with an atlas block the
    // shadow is lost and only the tiles whose table entry is 0 stay dark: the 16x16 screen-pixel
    // blocks around local lights at `rt_local_shadows` medium and above. The layer's layout is
    // `round(63 sqrt(v)) << 2 | min(class, 3)`, which the lighting reads to within 3/255 of
    // sqrt(v), and every writer and reader of the atlas takes it: the seven replacements of the
    // path (shaders/replace: 96ccb14ef981fd85, 0e64f14fae060d04, 002e93a6cc2aa355,
    // 07c93bfb77fecebb, dbdbf36298727135, b1eb5db361c10621, c07823591d4c66c0) and the two
    // translated programs below. Found by the instructions the layout is made of, in every
    // compute program the title built in a run at that setting: the store
    // `v_fma_f32 x, 63.0, sqrt, 0.5` / `v_min_u32 c, 3, k` / `v_lshl_or_b32 d, c, 6, x` (those
    // eight programs and no other) and the read `v_and_b32 v, 63, b` / `v_bfe_u32 b, b, 6, 2`
    // (the seven replaced ones). Two translated programs also store `round(63 sqrt(v))` alone,
    // class 0 (below): e6ac855a4cddb16d beside its encoded store, and eb9a057a81d18c42 only.
    // Every `v_fma_f32 x, 63.0, y, 0.5` of a `v_sqrt_f32` result among those programs is in one
    // of these nine.
    //
    // eb9a057a81d18c42, CS_TraceShadowRays_ScreenSpaceOnlyFullRes: it binds the atlas at table 1
    // +0x160 and its twin at +0x140 (`s_load_dwordx8` at 0x63f0 and 0x6344) and stores into both,
    // at 0x6404 and 0x6410, `v[5:8]`: v5 = `v_cvt_u32_f32` of `v_fma_f32 v5, 63.0, sqrt, 0.5`
    // (0x60d0-0x60ec), copied to v6..v8 (0x63b8-0x63d0) and not written in between. That is
    // `round(63 sqrt(v))` with class 0, the console's layout with no class bits; in the layer's it
    // is that value << 2. The stretch 0x60d8..0x60f0 makes room for the shift: of its two
    // `s_mov_b64 .., exec` (0x60d8 into s[36:37], 0x60dc into s[6:7]), which save the same exec,
    // the second goes, and its one read, `s_mov_b64 exec, s[6:7]` at 0x6318, reads s[36:37],
    // which nothing writes after 0x60d8 (its one other read is `s_bcnt1_i32_b64` at 0x61dc).
    // Every path to the stores runs 0x60d8..0x60f0, and nothing branches into it.
    Code {
        len: 29632,
        fnv: 0x40c3_10aa_bce1_82f4,
        from: 0x60d8,
        to: 0x60f0,
        every_host: true,
        words: &[
            0xBEA4_047E, // 60d8 s_mov_b64 s[36:37], exec (the title's)
            0xD54B_0005, // 60dc v_fma_f32 v5, 63.0, v5, 0.5 (the title's at 0x60e0)
            0x03C2_0AFF,
            0x427C_0000,
            0x7E0A_0F05, // 60e8 v_cvt_u32_f32 v5, v5 (0x60ec)
            0x340A_0A82, // 60ec v_lshlrev_b32 v5, 2, v5: the layer's layout, class 0
        ],
    },
    Code {
        len: 29632,
        fnv: 0x40c3_10aa_bce1_82f4,
        from: 0x6318,
        to: 0x631c,
        every_host: true,
        words: &[
            0xBEFE_0424, // 6318 s_mov_b64 exec, s[36:37] (s[6:7] in the title's code)
        ],
    },
    // e6ac855a4cddb16d, CS_TraceShadowRays_ScreenSpaceOnlyCheckerboard (it reads the atlas
    // nowhere). It stores two values into the atlas and its twin (table 1 +0x160 and +0x140, at
    // 0x70a8-0x70c4), one for each pixel of a checkerboard pair, chosen by `v_cndmask_b32` at
    // 0x7078 and 0x7084: the lane's own, v5 = `v_cvt_u32_f32` of `v_fma_f32 v9, 63.0, sqrt, 0.5`
    // (0x6ccc-0x6cec), class 0; and the other pixel's, v6 at 0x704c, either a neighbour's v5
    // (`quad_perm` copies at 0x6f5c, 0x6f64, 0x6f9c) or `min(class, 3) << 6 | value` made at
    // 0x6f94. The layer's layout takes both: v5 is shifted where it is made, so its copies are
    // too, and the store at 0x6f94 puts the value above the class. Room for the shift: the
    // title's three words there are `s_and_b32 s0, s80, exec_lo` (0x6cd4, 0x87007E50),
    // `s_mov_b32 s36, exec_lo` (0x6cd8, 0xBEA4037E) and `s_and_b32 s39, exec_lo, s0` (0x6cdc,
    // 0x8727007E). s0's reaching definition at 0x6cdc is the first of them (nothing between
    // writes s0, s80 or exec_lo), so s39 = exec_lo & (s80 & exec_lo) = s80 & exec_lo, and SCC,
    // which `s_and_b32` sets to s39 != 0 and `s_mov_b32` leaves, is the same. s0 is read nowhere
    // else before it is written again (0x6d4c on the path through 0x6cf8, 0x6f40 on the path
    // that branches to 0x6f1c; nothing branches into 0x6cd4..0x6cf0), so the two `s_and_b32`
    // become one, `s_and_b32 s39, s80, exec_lo`.
    Code {
        len: 32896,
        fnv: 0x342a_9848_c7dc_1377,
        from: 0x6cd4,
        to: 0x6cf0,
        every_host: true,
        words: &[
            0x8727_7E50, // 6cd4 s_and_b32 s39, s80, exec_lo (0x6cd4 and 0x6cdc)
            0xBEA4_037E, // 6cd8 s_mov_b32 s36, exec_lo (the title's)
            0xD54B_0009, // 6cdc v_fma_f32 v9, 63.0, v9, 0.5 (the title's at 0x6ce0)
            0x03C2_12FF,
            0x427C_0000,
            0x7E0A_0F09, // 6ce8 v_cvt_u32_f32 v5, v9 (0x6cec)
            0x340A_0A82, // 6cec v_lshlrev_b32 v5, 2, v5: the layer's layout, class 0
        ],
    },
    Code {
        len: 32896,
        fnv: 0x342a_9848_c7dc_1377,
        from: 0x6f94,
        to: 0x6f9c,
        every_host: true,
        words: &[
            0xD76F_0006, // 6f94 v_lshl_or_b32 v6, v6, 2, v7 (v6, v7, 6, v6)
            0x041D_0506,
        ],
    },
    // geektechniquestudios (larpcity/larp #2998), via rinsrevenge (VODKA #404).
    // CS_GenerateRayCoords (022eb4531da1421b), the atmospheric fog's classifier (issue #271,
    // larp #2998): rectangular patches of the previous frame's sky while panning past a bright
    // sky. Each group emits a 2x2 block of fog reconstruction tiles into one of two compacted
    // lists (an atomic reservation, then a store of the packed x:y). The final group can extend
    // one tile past the visible grid on either axis; a padded lane then takes a list slot, and
    // valid tiles are left out of the indirect reconstruction work. Padding must never take a
    // slot from either list: each lane past the grid is masked after the barriers and the
    // intermediate texture writes and before the reservation, with the same dimensions as the
    // list stride (s[12:13], the constants at 0xb90). A 16384x16384 D3D12 fog image has at most
    // 2048x2048 8x8 tiles, so even two lists of width*height entries fit signed 32-bit indices.
    // Surviving lanes keep the title's list selection, descriptor, index and packed coordinate.
    // The last instruction keeps its original offset: the code is followed by a PC-relative
    // lookup table read during the preceding texture work. (crates/larp-shader/tests/
    // fog_tile_bounds.rs decodes the guard and runs it on synthetic grids.)
    Code {
        len: 2240,
        fnv: 0x344d_95a2_00f6_26b7,
        from: 0x708,
        to: 0x718,
        every_host: true,
        words: &[
            0xBF88_002A, // 708 s_cbranch_execz 0x7b4 (the same exit, after the last barrier)
            0xF424_0318, // 70c s_buffer_load_dwordx2 s[12:13], s[48:51], 0xb90 (width, height)
            0xFA00_0B90, // 710
            0xBF8C_C07F, // 714 s_waitcnt lgkmcnt(0)
        ],
    },
    Code {
        len: 2240,
        fnv: 0x344d_95a2_00f6_26b7,
        from: 0x750,
        to: 0x75c,
        every_host: true,
        words: include!("fog_tile_bounds.rs"),
    },
    Code {
        len: 2240,
        fnv: 0x344d_95a2_00f6_26b7,
        from: 0x76c,
        to: 0x780,
        every_host: true,
        words: &[
            0xD501_0002, // 76c v_cndmask_b32 v2, 1, 0, s4 (folds the list-select XOR)
            0x0011_0081, // 770
            0xD76F_0000, // 774 v_lshl_or_b32 v0, v0, 16, v5 (packs x:y)
            0x0415_2100, // 778
            0x7E02_0280, // 77c v_mov_b32 v1, 0 (an unused output channel)
        ],
    },
    Code {
        len: 2240,
        fnv: 0x344d_95a2_00f6_26b7,
        from: 0x798,
        to: 0x79c,
        every_host: true,
        words: &[
            0x9304_0D0C, // 798 s_mul_i32 s4, s12, s13 (the list stride)
        ],
    },
    // PS_*PBR_MATERIAL_* (the lighting of the picture and of mirrors): the local lights that light
    // figures only. A light whose flags have bit 17 is skipped on every pixel whose stencil is not
    // a figure's (material 1 or 5): `s = figure || !(flags & 0x20000)`, the s_or_b32 replaced here
    // by its second half (s_mov_b32): such a light is skipped on figures too. They are made for a
    // scene whose shade has traced light in it. Without rays the shade is darker, the exposure
    // opens, and these, which no shadow holds back, left the player white under any roof or tree
    // and in the shadow of a building, and normal again towards the sun.
    Code { len: 36736, fnv: 0xe44ec9f8cb6ebee1, every_host: true, from: 0x42a0, to: 0x42a4, words: &[0xBE8A030A] }, // PS_MIRROR_PBR_MATERIAL_ANISOTROPY_5f34c83e
    Code { len: 35776, fnv: 0xe2f7cbfa9311fd70, every_host: true, from: 0x3f9c, to: 0x3fa0, words: &[0xBE8A030A] }, // PS_MIRROR_PBR_MATERIAL_BLURTRANSMISSION_5f34c83e
    Code { len: 39104, fnv: 0xe1b819cd28e6e271, every_host: true, from: 0x4ca4, to: 0x4ca8, words: &[0xBE820302] }, // PS_MIRROR_PBR_MATERIAL_CLEARCOAT_5f34c83e
    Code { len: 40128, fnv: 0x15b696400172f6a0, every_host: true, from: 0x4fa0, to: 0x4fa4, words: &[0xBE820302] }, // PS_MIRROR_PBR_MATERIAL_CLEARCOAT_ANISOTROPY_5f34c83e
    Code { len: 47616, fnv: 0xa38e33275527f562, every_host: true, from: 0x5e54, to: 0x5e58, words: &[0xBE830303] }, // PS_MIRROR_PBR_MATERIAL_CLEARCOAT_DIFFRACTION_5f34c83e
    Code { len: 56256, fnv: 0x9658c8aa42280aa6, every_host: true, from: 0x7644, to: 0x7648, words: &[0xBE830303] }, // PS_MIRROR_PBR_MATERIAL_CLEARCOAT_GLINTS_5f34c83e
    Code { len: 40960, fnv: 0x96d424800db28ccd, every_host: true, from: 0x51e0, to: 0x51e4, words: &[0xBE820302] }, // PS_MIRROR_PBR_MATERIAL_CLEARCOAT_IRIDESCENCE_5f34c83e
    Code { len: 48128, fnv: 0x14cf4e3b1775268b, every_host: true, from: 0x5e70, to: 0x5e74, words: &[0xBE830303] }, // PS_MIRROR_PBR_MATERIAL_CLEARCOAT_RADIAL_DIFFRACTION_5f34c83e
    Code { len: 40448, fnv: 0x1c301446435d2ff2, every_host: true, from: 0x49c4, to: 0x49c8, words: &[0xBE850305] }, // PS_MIRROR_PBR_MATERIAL_DIFFRACTION_5f34c83e
    Code { len: 36160, fnv: 0x4fd16371cf7f05fc, every_host: true, from: 0x40f4, to: 0x40f8, words: &[0xBE8A030A] }, // PS_MIRROR_PBR_MATERIAL_EMISSIVE_5f34c83e
    Code { len: 39296, fnv: 0x28b292e7d75c12c7, every_host: true, from: 0x49f8, to: 0x49fc, words: &[0xBE830303] }, // PS_MIRROR_PBR_MATERIAL_EMISSIVE_DIFFRACTION_5f34c83e
    Code { len: 36992, fnv: 0x5d96faff23aca11f, every_host: true, from: 0x4370, to: 0x4374, words: &[0xBE820302] }, // PS_MIRROR_PBR_MATERIAL_EMISSIVE_RETROREFLECTION_5f34c83e
    Code { len: 40704, fnv: 0x8a3a61c54455935f, every_host: true, from: 0x4fe8, to: 0x4fec, words: &[0xBE830303] }, // PS_MIRROR_PBR_MATERIAL_EYE_5f34c83e
    Code { len: 42688, fnv: 0xafab00249b59971f, every_host: true, from: 0x5278, to: 0x527c, words: &[0xBE830303] }, // PS_MIRROR_PBR_MATERIAL_EYE_RETROREFLECTION_5f34c83e
    Code { len: 50880, fnv: 0xaa3ff0db0a1335db, every_host: true, from: 0x6684, to: 0x6688, words: &[0xBE830303] }, // PS_MIRROR_PBR_MATERIAL_GLINTS_5f34c83e
    Code { len: 33856, fnv: 0x68a476d4169a12e2, every_host: true, from: 0x4074, to: 0x4078, words: &[0xBE820302] }, // PS_MIRROR_PBR_MATERIAL_HAIR_5f34c83e
    Code { len: 36096, fnv: 0xc4f1632ea43cb470, every_host: true, from: 0x4648, to: 0x464c, words: &[0xBE820302] }, // PS_MIRROR_PBR_MATERIAL_HAZE_5f34c83e
    Code { len: 39232, fnv: 0xa98e4f9787092a41, every_host: true, from: 0x48e8, to: 0x48ec, words: &[0xBE850305] }, // PS_MIRROR_PBR_MATERIAL_IRIDESCENCE_5f34c83e
    Code { len: 40448, fnv: 0x65835570c1dc23ad, every_host: true, from: 0x4910, to: 0x4914, words: &[0xBE850305] }, // PS_MIRROR_PBR_MATERIAL_RADIAL_DIFFRACTION_5f34c83e
    Code { len: 36736, fnv: 0xf90a96229d2a6a20, every_host: true, from: 0x439c, to: 0x43a0, words: &[0xBE820302] }, // PS_MIRROR_PBR_MATERIAL_RETROREFLECTION_5f34c83e
    Code { len: 41344, fnv: 0x2f0fd36cae4d1e47, every_host: true, from: 0x4c70, to: 0x4c74, words: &[0xBE820302] }, // PS_MIRROR_PBR_MATERIAL_RETROREFLECTION_DIFFRACTION_5f34c83e
    Code { len: 39744, fnv: 0x76a7a5aa1d34a6b7, every_host: true, from: 0x4d48, to: 0x4d4c, words: &[0xBE8A030A] }, // PS_MIRROR_PBR_MATERIAL_SHEEN_5f34c83e
    Code { len: 40896, fnv: 0x84bd54552f72b538, every_host: true, from: 0x51bc, to: 0x51c0, words: &[0xBE8A030A] }, // PS_MIRROR_PBR_MATERIAL_SHEEN_ANISOTROPY_5f34c83e
    Code { len: 41472, fnv: 0x6659583432ab6ff8, every_host: true, from: 0x5248, to: 0x524c, words: &[0xBE8A030A] }, // PS_MIRROR_PBR_MATERIAL_SHEEN_ANISOTROPY_SSS_5f34c83e
    Code { len: 41536, fnv: 0x02df88e3924c8504, every_host: true, from: 0x5310, to: 0x5314, words: &[0xBE830303] }, // PS_MIRROR_PBR_MATERIAL_SHEEN_IRIDESCENCE_5f34c83e
    Code { len: 35584, fnv: 0x9233b17677bcb050, every_host: true, from: 0x40a0, to: 0x40a4, words: &[0xBE820302] }, // PS_MIRROR_PBR_MATERIAL_SKIN_5f34c83e
    Code { len: 34496, fnv: 0x445391341bc98a25, every_host: true, from: 0x3ee4, to: 0x3ee8, words: &[0xBE820302] }, // PS_MIRROR_PBR_MATERIAL_STANDARD_5f34c83e
    Code { len: 51712, fnv: 0x793b55894a43b5fb, every_host: true, from: 0x68a4, to: 0x68a8, words: &[0xBE830303] }, // PS_MIRROR_PBR_MATERIAL_TERRAIN_GLINTS_5f34c83e
    Code { len: 53184, fnv: 0x6db06721e0b5392c, every_host: true, from: 0x69e0, to: 0x69e4, words: &[0xBE820302] }, // PS_MIRROR_PBR_MATERIAL_TERRAIN_GLINTS_TRANSLUCENCY_5f34c83e
    Code { len: 35776, fnv: 0x7e4ba72d8ce4579f, every_host: true, from: 0x404c, to: 0x4050, words: &[0xBE830303] }, // PS_MIRROR_PBR_MATERIAL_TRANSLUCENCY_5f34c83e
    Code { len: 19072, fnv: 0x1a951e65487620f1, every_host: true, from: 0x1be4, to: 0x1be8, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_ANISOTROPY_42ad1e50
    Code { len: 30016, fnv: 0x59f2f09bae87f744, every_host: true, from: 0x2f80, to: 0x2f84, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_ANISOTROPY_GLOBAL_GLINTS_27310b67
    Code { len: 23616, fnv: 0x828d1e92d80cfea5, every_host: true, from: 0x26e8, to: 0x26ec, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_ANISOTROPY_UNDERWATER_d91a9f83
    Code { len: 22144, fnv: 0x2d36b6a00f3ba473, every_host: true, from: 0x2028, to: 0x202c, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_ANISOTROPY_WETNESS_eeda3dd7
    Code { len: 20928, fnv: 0xf7e268a291c01c72, every_host: true, from: 0x197c, to: 0x1980, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_BLURTRANSMISSION_42ad1e50
    Code { len: 31872, fnv: 0x2e935ed190502b25, every_host: true, from: 0x2d84, to: 0x2d88, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_BLURTRANSMISSION_GLOBAL_GLINTS_27310b67
    Code { len: 25280, fnv: 0x32248033576b411d, every_host: true, from: 0x245c, to: 0x2460, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_BLURTRANSMISSION_UNDERWATER_d91a9f83
    Code { len: 24000, fnv: 0xad9ff60956e553ce, every_host: true, from: 0x1de0, to: 0x1de4, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_BLURTRANSMISSION_WETNESS_eeda3dd7
    Code { len: 19520, fnv: 0x1ed4402a6bf28fff, every_host: true, from: 0x1c24, to: 0x1c28, words: &[0xBE810301] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_42ad1e50
    Code { len: 20160, fnv: 0x0d865977adbcb475, every_host: true, from: 0x1e20, to: 0x1e24, words: &[0xBE810301] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_ANISOTROPY_42ad1e50
    Code { len: 30592, fnv: 0x395f05843220036c, every_host: true, from: 0x3218, to: 0x321c, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_ANISOTROPY_GLOBAL_GLINTS_27310b67
    Code { len: 24640, fnv: 0x47c174bbd1ba3d59, every_host: true, from: 0x28e8, to: 0x28ec, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_ANISOTROPY_UNDERWATER_d91a9f83
    Code { len: 23168, fnv: 0x134cd8918d037ae2, every_host: true, from: 0x22a8, to: 0x22ac, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_ANISOTROPY_WETNESS_eeda3dd7
    Code { len: 23552, fnv: 0xa7faf77f079ac446, every_host: true, from: 0x1c94, to: 0x1c98, words: &[0xBE810301] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_DIFFRACTION_42ad1e50
    Code { len: 33856, fnv: 0x43f281dab2e6bfb8, every_host: true, from: 0x3080, to: 0x3084, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 27968, fnv: 0x6bfe1097ddcf2d2a, every_host: true, from: 0x2784, to: 0x2788, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 26496, fnv: 0xaaf64e6f89d6fc76, every_host: true, from: 0x211c, to: 0x2120, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 32896, fnv: 0xa902f97247ff12d7, every_host: true, from: 0x302c, to: 0x3030, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_GLINTS_42ad1e50
    Code { len: 33024, fnv: 0x7ec76ffc96b6f478, every_host: true, from: 0x30d4, to: 0x30d8, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_GLINTS_GLOBAL_GLINTS_27310b67
    Code { len: 37504, fnv: 0xb64b4160ca87d35d, every_host: true, from: 0x3b58, to: 0x3b5c, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_GLINTS_UNDERWATER_d91a9f83
    Code { len: 33216, fnv: 0x01fced9e9a38cb06, every_host: true, from: 0x31b0, to: 0x31b4, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_GLINTS_WETNESS_eeda3dd7
    Code { len: 29824, fnv: 0x74ea7b037b61b673, every_host: true, from: 0x2fbc, to: 0x2fc0, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_GLOBAL_GLINTS_27310b67
    Code { len: 20736, fnv: 0xad91cff647f89cda, every_host: true, from: 0x1ca8, to: 0x1cac, words: &[0xBE810301] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_IRIDESCENCE_42ad1e50
    Code { len: 31040, fnv: 0x6b9b15363ee85e82, every_host: true, from: 0x3024, to: 0x3028, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_IRIDESCENCE_GLOBAL_GLINTS_27310b67
    Code { len: 25280, fnv: 0x329ab2a5ecddcd64, every_host: true, from: 0x2770, to: 0x2774, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_IRIDESCENCE_UNDERWATER_d91a9f83
    Code { len: 23808, fnv: 0x187fb3a14fc98d33, every_host: true, from: 0x2120, to: 0x2124, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_IRIDESCENCE_WETNESS_eeda3dd7
    Code { len: 24064, fnv: 0xec96a6edb13aefd3, every_host: true, from: 0x1c88, to: 0x1c8c, words: &[0xBE810301] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_RADIAL_DIFFRACTION_42ad1e50
    Code { len: 34432, fnv: 0x717959f260959bb4, every_host: true, from: 0x305c, to: 0x3060, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_RADIAL_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 28416, fnv: 0xa4bdd1f76a033537, every_host: true, from: 0x2764, to: 0x2768, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_RADIAL_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 27008, fnv: 0x1eb1e8ecffeec638, every_host: true, from: 0x20f8, to: 0x20fc, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_RADIAL_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 24128, fnv: 0x8879d4d106172271, every_host: true, from: 0x2718, to: 0x271c, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_UNDERWATER_d91a9f83
    Code { len: 22656, fnv: 0x414391764bd69249, every_host: true, from: 0x20b0, to: 0x20b4, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_WETNESS_eeda3dd7
    Code { len: 20928, fnv: 0xaa9011846b3bc20e, every_host: true, from: 0x1b30, to: 0x1b34, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_DIFFRACTION_42ad1e50
    Code { len: 31872, fnv: 0xb6f3e5feb1792249, every_host: true, from: 0x2ed8, to: 0x2edc, words: &[0xBE850305] }, // PS_NoDir_PBR_MATERIAL_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 25472, fnv: 0x3725471ee8f3252b, every_host: true, from: 0x25dc, to: 0x25e0, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 24064, fnv: 0xa20054f7a49e1623, every_host: true, from: 0x1f6c, to: 0x1f70, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 18560, fnv: 0x29e60ae3a3d798ba, every_host: true, from: 0x1a44, to: 0x1a48, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_42ad1e50
    Code { len: 19840, fnv: 0xd9a6276d971a0284, every_host: true, from: 0x1b80, to: 0x1b84, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_DIFFRACTION_42ad1e50
    Code { len: 30080, fnv: 0xc441e0906ffa5451, every_host: true, from: 0x2ef8, to: 0x2efc, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 24512, fnv: 0x35a0ca20a088cb75, every_host: true, from: 0x2688, to: 0x268c, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 23040, fnv: 0xaac842ae83dfacfd, every_host: true, from: 0x1f60, to: 0x1f64, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 29568, fnv: 0xf8c3eb1be412c75e, every_host: true, from: 0x2e44, to: 0x2e48, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_GLOBAL_GLINTS_27310b67
    Code { len: 19584, fnv: 0x71f9e0e6e58179a4, every_host: true, from: 0x1b88, to: 0x1b8c, words: &[0xBE810301] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_RETROREFLECTION_42ad1e50
    Code { len: 29888, fnv: 0xb34bc11476f3ac2c, every_host: true, from: 0x2f54, to: 0x2f58, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_RETROREFLECTION_GLOBAL_GLINTS_27310b67
    Code { len: 23872, fnv: 0x0c4261c82e0fc0aa, every_host: true, from: 0x2644, to: 0x2648, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_RETROREFLECTION_UNDERWATER_d91a9f83
    Code { len: 22720, fnv: 0xedb103dc43b25042, every_host: true, from: 0x1fd0, to: 0x1fd4, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_RETROREFLECTION_WETNESS_eeda3dd7
    Code { len: 23168, fnv: 0x3268a92bca690772, every_host: true, from: 0x2578, to: 0x257c, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_UNDERWATER_d91a9f83
    Code { len: 21696, fnv: 0xf094ea7e7f228e36, every_host: true, from: 0x1ed0, to: 0x1ed4, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_WETNESS_eeda3dd7
    Code { len: 25856, fnv: 0x84323ef9249bda93, every_host: true, from: 0x2908, to: 0x290c, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_EYE_42ad1e50
    Code { len: 40896, fnv: 0x82b7d3fc4393fc53, every_host: true, from: 0x443c, to: 0x4440, words: &[0xBE8A031E] }, // PS_NoDir_PBR_MATERIAL_EYE_GLOBAL_GLINTS_27310b67
    Code { len: 28928, fnv: 0x5211ad35a9011e45, every_host: true, from: 0x2a98, to: 0x2a9c, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_EYE_RETROREFLECTION_42ad1e50
    Code { len: 46272, fnv: 0x1facce8aabafac10, every_host: true, from: 0x4628, to: 0x462c, words: &[0xBE8C030C] }, // PS_NoDir_PBR_MATERIAL_EYE_RETROREFLECTION_GLOBAL_GLINTS_27310b67
    Code { len: 33472, fnv: 0x994d695414c47f7a, every_host: true, from: 0x357c, to: 0x3580, words: &[0xBE850305] }, // PS_NoDir_PBR_MATERIAL_EYE_RETROREFLECTION_UNDERWATER_d91a9f83
    Code { len: 29248, fnv: 0x2eaf53b66d4f1e52, every_host: true, from: 0x2be8, to: 0x2bec, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_EYE_RETROREFLECTION_WETNESS_eeda3dd7
    Code { len: 30400, fnv: 0x95310a9615813b95, every_host: true, from: 0x3400, to: 0x3404, words: &[0xBE850305] }, // PS_NoDir_PBR_MATERIAL_EYE_UNDERWATER_d91a9f83
    Code { len: 26176, fnv: 0xb6df26d743cdb6cf, every_host: true, from: 0x2a60, to: 0x2a64, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_EYE_WETNESS_eeda3dd7
    Code { len: 30016, fnv: 0x6983c7b4602673e5, every_host: true, from: 0x2bbc, to: 0x2bc0, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_GLINTS_42ad1e50
    Code { len: 30208, fnv: 0x0de14b48e4b22184, every_host: true, from: 0x2c6c, to: 0x2c70, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_GLINTS_GLOBAL_GLINTS_27310b67
    Code { len: 34624, fnv: 0x46133c998857a85b, every_host: true, from: 0x36e4, to: 0x36e8, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_GLINTS_UNDERWATER_d91a9f83
    Code { len: 30272, fnv: 0x5ccb886fb3403b6d, every_host: true, from: 0x2cc4, to: 0x2cc8, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_GLINTS_WETNESS_eeda3dd7
    Code { len: 18304, fnv: 0x9250fca21b9594d4, every_host: true, from: 0x1e5c, to: 0x1e60, words: &[0xBE810301] }, // PS_NoDir_PBR_MATERIAL_HAIR_42ad1e50
    Code { len: 20096, fnv: 0x5047632c1d60149c, every_host: true, from: 0x20f8, to: 0x20fc, words: &[0xBE810301] }, // PS_NoDir_PBR_MATERIAL_HAIR_GLOBAL_GLINTS_27310b67
    Code { len: 22912, fnv: 0xd7d16189efb9ae2d, every_host: true, from: 0x2964, to: 0x2968, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_HAIR_UNDERWATER_d91a9f83
    Code { len: 20160, fnv: 0xab0bc80f7932b6a0, every_host: true, from: 0x2100, to: 0x2104, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_HAIR_WETNESS_eeda3dd7
    Code { len: 18688, fnv: 0xa5e2f621ae47113a, every_host: true, from: 0x193c, to: 0x1940, words: &[0xBE810301] }, // PS_NoDir_PBR_MATERIAL_HAZE_42ad1e50
    Code { len: 21568, fnv: 0xbc50579a7371ffb0, every_host: true, from: 0x1d34, to: 0x1d38, words: &[0xBE810301] }, // PS_NoDir_PBR_MATERIAL_HAZE_GLOBAL_GLINTS_27310b67
    Code { len: 23296, fnv: 0xb09bb81a60b553d0, every_host: true, from: 0x240c, to: 0x2410, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_HAZE_UNDERWATER_d91a9f83
    Code { len: 21696, fnv: 0x1a2842f6994092e1, every_host: true, from: 0x1d70, to: 0x1d74, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_HAZE_WETNESS_eeda3dd7
    Code { len: 19456, fnv: 0xd99064fc650eb70f, every_host: true, from: 0x19fc, to: 0x1a00, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_IRIDESCENCE_42ad1e50
    Code { len: 31424, fnv: 0xfe8e32eeb35e3a89, every_host: true, from: 0x2dc8, to: 0x2dcc, words: &[0xBE850305] }, // PS_NoDir_PBR_MATERIAL_IRIDESCENCE_GLOBAL_GLINTS_27310b67
    Code { len: 24064, fnv: 0x54c6f0d8e4e8fd3c, every_host: true, from: 0x24f4, to: 0x24f8, words: &[0xBE850305] }, // PS_NoDir_PBR_MATERIAL_IRIDESCENCE_UNDERWATER_d91a9f83
    Code { len: 23552, fnv: 0xbd08996b1d93dfc1, every_host: true, from: 0x1e64, to: 0x1e68, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_IRIDESCENCE_WETNESS_eeda3dd7
    Code { len: 20864, fnv: 0x3de9b1ef760615ea, every_host: true, from: 0x1a10, to: 0x1a14, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_RADIAL_DIFFRACTION_42ad1e50
    Code { len: 31552, fnv: 0xd27c1ced50827ce4, every_host: true, from: 0x2dc0, to: 0x2dc4, words: &[0xBE850305] }, // PS_NoDir_PBR_MATERIAL_RADIAL_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 25152, fnv: 0x1fc4c41e353d18d6, every_host: true, from: 0x24d8, to: 0x24dc, words: &[0xBE850305] }, // PS_NoDir_PBR_MATERIAL_RADIAL_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 23872, fnv: 0x597bdfc7afd64943, every_host: true, from: 0x1e5c, to: 0x1e60, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_RADIAL_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 19136, fnv: 0x2596e9cd35933d04, every_host: true, from: 0x1a88, to: 0x1a8c, words: &[0xBE810301] }, // PS_NoDir_PBR_MATERIAL_RETROREFLECTION_42ad1e50
    Code { len: 22144, fnv: 0x47552cdb61b9ab79, every_host: true, from: 0x1b40, to: 0x1b44, words: &[0xBE810301] }, // PS_NoDir_PBR_MATERIAL_RETROREFLECTION_DIFFRACTION_42ad1e50
    Code { len: 32192, fnv: 0x1162269ec841ef67, every_host: true, from: 0x2eb8, to: 0x2ebc, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_RETROREFLECTION_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 26368, fnv: 0xde637d4e4663fc81, every_host: true, from: 0x2624, to: 0x2628, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_RETROREFLECTION_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 25280, fnv: 0x8d2ddedeab2a5c55, every_host: true, from: 0x1f74, to: 0x1f78, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_RETROREFLECTION_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 29440, fnv: 0x3d5423be2b0d6345, every_host: true, from: 0x2e58, to: 0x2e5c, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_RETROREFLECTION_GLOBAL_GLINTS_27310b67
    Code { len: 23616, fnv: 0xdb3c896eef615443, every_host: true, from: 0x2560, to: 0x2564, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_RETROREFLECTION_UNDERWATER_d91a9f83
    Code { len: 22272, fnv: 0x1cbe1e18f5a0fcda, every_host: true, from: 0x1ef0, to: 0x1ef4, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_RETROREFLECTION_WETNESS_eeda3dd7
    Code { len: 20096, fnv: 0x963ff6595ae43b1b, every_host: true, from: 0x1d14, to: 0x1d18, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_SHEEN_42ad1e50
    Code { len: 21440, fnv: 0xf3949ba127773d57, every_host: true, from: 0x216c, to: 0x2170, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_SHEEN_ANISOTROPY_42ad1e50
    Code { len: 32320, fnv: 0xda42da462276f12d, every_host: true, from: 0x3584, to: 0x3588, words: &[0xBE850305] }, // PS_NoDir_PBR_MATERIAL_SHEEN_ANISOTROPY_GLOBAL_GLINTS_27310b67
    Code { len: 21824, fnv: 0x485f490bd45102f7, every_host: true, from: 0x22c0, to: 0x22c4, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_SHEEN_ANISOTROPY_SSS_42ad1e50
    Code { len: 33088, fnv: 0x743bb907351f0918, every_host: true, from: 0x3754, to: 0x3758, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_SHEEN_ANISOTROPY_SSS_GLOBAL_GLINTS_27310b67
    Code { len: 26304, fnv: 0xe85932623b09112b, every_host: true, from: 0x2d6c, to: 0x2d70, words: &[0xBE850305] }, // PS_NoDir_PBR_MATERIAL_SHEEN_ANISOTROPY_SSS_UNDERWATER_d91a9f83
    Code { len: 24832, fnv: 0x8a5c6a05851b9ef3, every_host: true, from: 0x2728, to: 0x272c, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_SHEEN_ANISOTROPY_SSS_WETNESS_eeda3dd7
    Code { len: 25664, fnv: 0x6b1d87240d755a16, every_host: true, from: 0x2c0c, to: 0x2c10, words: &[0xBE850305] }, // PS_NoDir_PBR_MATERIAL_SHEEN_ANISOTROPY_UNDERWATER_d91a9f83
    Code { len: 24576, fnv: 0xd756d4f0768a2197, every_host: true, from: 0x25f8, to: 0x25fc, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_SHEEN_ANISOTROPY_WETNESS_eeda3dd7
    Code { len: 31040, fnv: 0xdd3e3ccd230122ab, every_host: true, from: 0x3158, to: 0x315c, words: &[0xBE850305] }, // PS_NoDir_PBR_MATERIAL_SHEEN_GLOBAL_GLINTS_27310b67
    Code { len: 21248, fnv: 0xe4d818095dc67b7d, every_host: true, from: 0x1da4, to: 0x1da8, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_SHEEN_IRIDESCENCE_42ad1e50
    Code { len: 32256, fnv: 0x70da9d6c4338ccf7, every_host: true, from: 0x31f0, to: 0x31f4, words: &[0xBE850305] }, // PS_NoDir_PBR_MATERIAL_SHEEN_IRIDESCENCE_GLOBAL_GLINTS_27310b67
    Code { len: 25664, fnv: 0xb220a87b43254719, every_host: true, from: 0x284c, to: 0x2850, words: &[0xBE850305] }, // PS_NoDir_PBR_MATERIAL_SHEEN_IRIDESCENCE_UNDERWATER_d91a9f83
    Code { len: 24320, fnv: 0xded5d6412c14de21, every_host: true, from: 0x21f8, to: 0x21fc, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_SHEEN_IRIDESCENCE_WETNESS_eeda3dd7
    Code { len: 24448, fnv: 0x3053d862dab6d881, every_host: true, from: 0x27d4, to: 0x27d8, words: &[0xBE850305] }, // PS_NoDir_PBR_MATERIAL_SHEEN_UNDERWATER_d91a9f83
    Code { len: 23360, fnv: 0x1e51aabb587fbc53, every_host: true, from: 0x21a0, to: 0x21a4, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_SHEEN_WETNESS_eeda3dd7
    Code { len: 21376, fnv: 0xa9b365a742685fee, every_host: true, from: 0x20d4, to: 0x20d8, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_SKIN_42ad1e50
    Code { len: 24256, fnv: 0x487b9ef6405fd61d, every_host: true, from: 0x249c, to: 0x24a0, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_SKIN_GLOBAL_GLINTS_27310b67
    Code { len: 25920, fnv: 0xad7b2ddd32a34960, every_host: true, from: 0x2ba4, to: 0x2ba8, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_SKIN_UNDERWATER_d91a9f83
    Code { len: 24448, fnv: 0x382b6a2417634b33, every_host: true, from: 0x2510, to: 0x2514, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_SKIN_WETNESS_eeda3dd7
    Code { len: 17024, fnv: 0xeeef36bbfdc2be68, every_host: true, from: 0x18e4, to: 0x18e8, words: &[0xBE810301] }, // PS_NoDir_PBR_MATERIAL_STANDARD_42ad1e50
    Code { len: 27392, fnv: 0x9eee9588a8a3fa70, every_host: true, from: 0x2cf4, to: 0x2cf8, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_STANDARD_GLOBAL_GLINTS_27310b67
    Code { len: 21440, fnv: 0x9647c0449d4f274a, every_host: true, from: 0x23c8, to: 0x23cc, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_STANDARD_UNDERWATER_d91a9f83
    Code { len: 20224, fnv: 0xfa23eef901709f9f, every_host: true, from: 0x1d58, to: 0x1d5c, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_STANDARD_WETNESS_eeda3dd7
    Code { len: 30848, fnv: 0xd5925f5370c9eea5, every_host: true, from: 0x2dec, to: 0x2df0, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_TERRAIN_GLINTS_42ad1e50
    Code { len: 31040, fnv: 0x68d105468c99b13d, every_host: true, from: 0x2e8c, to: 0x2e90, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_TERRAIN_GLINTS_GLOBAL_GLINTS_27310b67
    Code { len: 32000, fnv: 0x0df0ce1e646048ec, every_host: true, from: 0x2e70, to: 0x2e74, words: &[0xBE810301] }, // PS_NoDir_PBR_MATERIAL_TERRAIN_GLINTS_TRANSLUCENCY_42ad1e50
    Code { len: 32128, fnv: 0x709f2db6c5c4b82d, every_host: true, from: 0x2efc, to: 0x2f00, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_TERRAIN_GLINTS_TRANSLUCENCY_GLOBAL_GLINTS_27310b67
    Code { len: 36608, fnv: 0xff25bfbc43fcacf4, every_host: true, from: 0x3954, to: 0x3958, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_TERRAIN_GLINTS_TRANSLUCENCY_UNDERWATER_d91a9f83
    Code { len: 32448, fnv: 0x37b2ef8c68d4266c, every_host: true, from: 0x2ff4, to: 0x2ff8, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_TERRAIN_GLINTS_TRANSLUCENCY_WETNESS_eeda3dd7
    Code { len: 35264, fnv: 0xc358c1152720b333, every_host: true, from: 0x38a4, to: 0x38a8, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_TERRAIN_GLINTS_UNDERWATER_d91a9f83
    Code { len: 31168, fnv: 0x3ec3550f3016dbba, every_host: true, from: 0x2f28, to: 0x2f2c, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_TERRAIN_GLINTS_WETNESS_eeda3dd7
    Code { len: 18176, fnv: 0x8bc04b47744a88c5, every_host: true, from: 0x1984, to: 0x1988, words: &[0xBE810301] }, // PS_NoDir_PBR_MATERIAL_TRANSLUCENCY_42ad1e50
    Code { len: 28480, fnv: 0x780fe5e80f541d9e, every_host: true, from: 0x2d3c, to: 0x2d40, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_TRANSLUCENCY_GLOBAL_GLINTS_27310b67
    Code { len: 22656, fnv: 0x1d45b32930c89021, every_host: true, from: 0x2454, to: 0x2458, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_TRANSLUCENCY_UNDERWATER_d91a9f83
    Code { len: 21312, fnv: 0xe7a356a3b9a3dfae, every_host: true, from: 0x1dd8, to: 0x1ddc, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_TRANSLUCENCY_WETNESS_eeda3dd7
    Code { len: 22656, fnv: 0xb189702082e0aa55, every_host: true, from: 0x2a0c, to: 0x2a10, words: &[0xBE820302] }, // PS_PBR_MATERIAL_ANISOTROPY_42ad1e50
    Code { len: 37824, fnv: 0x71a24a953f6032ec, every_host: true, from: 0x4e08, to: 0x4e0c, words: &[0xBE840304] }, // PS_PBR_MATERIAL_ANISOTROPY_GLOBAL_GLINTS_27310b67
    Code { len: 29056, fnv: 0xa7bea7d10180d1a4, every_host: true, from: 0x3c00, to: 0x3c04, words: &[0xBE840304] }, // PS_PBR_MATERIAL_ANISOTROPY_UNDERWATER_d91a9f83
    Code { len: 26240, fnv: 0x6f04ff825a4781fd, every_host: true, from: 0x3058, to: 0x305c, words: &[0xBE830303] }, // PS_PBR_MATERIAL_ANISOTROPY_WETNESS_eeda3dd7
    Code { len: 24448, fnv: 0xe2057a02d5c413f1, every_host: true, from: 0x272c, to: 0x2730, words: &[0xBE820302] }, // PS_PBR_MATERIAL_BLURTRANSMISSION_42ad1e50
    Code { len: 39488, fnv: 0xd6d169c6b5f10c52, every_host: true, from: 0x4b74, to: 0x4b78, words: &[0xBE840304] }, // PS_PBR_MATERIAL_BLURTRANSMISSION_GLOBAL_GLINTS_27310b67
    Code { len: 30592, fnv: 0xefd335540ce2bc73, every_host: true, from: 0x38fc, to: 0x3900, words: &[0xBE840304] }, // PS_PBR_MATERIAL_BLURTRANSMISSION_UNDERWATER_d91a9f83
    Code { len: 27968, fnv: 0x456d2cf64c23458f, every_host: true, from: 0x2d78, to: 0x2d7c, words: &[0xBE830303] }, // PS_PBR_MATERIAL_BLURTRANSMISSION_WETNESS_eeda3dd7
    Code { len: 23360, fnv: 0xf62d50e6e29634de, every_host: true, from: 0x2b44, to: 0x2b48, words: &[0xBE810301] }, // PS_PBR_MATERIAL_CLEARCOAT_42ad1e50
    Code { len: 24128, fnv: 0x11568410e684bfa0, every_host: true, from: 0x2db0, to: 0x2db4, words: &[0xBE810301] }, // PS_PBR_MATERIAL_CLEARCOAT_ANISOTROPY_42ad1e50
    Code { len: 38336, fnv: 0x1da7f1bcd5302315, every_host: true, from: 0x5084, to: 0x5088, words: &[0xBE830303] }, // PS_PBR_MATERIAL_CLEARCOAT_ANISOTROPY_GLOBAL_GLINTS_27310b67
    Code { len: 30336, fnv: 0x190aa831b837a458, every_host: true, from: 0x3f60, to: 0x3f64, words: &[0xBE820302] }, // PS_PBR_MATERIAL_CLEARCOAT_ANISOTROPY_UNDERWATER_d91a9f83
    Code { len: 27712, fnv: 0x32784e232f7ca56c, every_host: true, from: 0x3448, to: 0x344c, words: &[0xBE820302] }, // PS_PBR_MATERIAL_CLEARCOAT_ANISOTROPY_WETNESS_eeda3dd7
    Code { len: 31616, fnv: 0xb02cdbb7cfabcaf5, every_host: true, from: 0x3c58, to: 0x3c5c, words: &[0xBE810301] }, // PS_PBR_MATERIAL_CLEARCOAT_DIFFRACTION_42ad1e50
    Code { len: 45760, fnv: 0xd37ed0027cbb56c5, every_host: true, from: 0x5f08, to: 0x5f0c, words: &[0xBE840304] }, // PS_PBR_MATERIAL_CLEARCOAT_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 37824, fnv: 0xa213ee70d89378a7, every_host: true, from: 0x4e24, to: 0x4e28, words: &[0xBE840304] }, // PS_PBR_MATERIAL_CLEARCOAT_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 35136, fnv: 0x2645416a37bfe39b, every_host: true, from: 0x42cc, to: 0x42d0, words: &[0xBE830303] }, // PS_PBR_MATERIAL_CLEARCOAT_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 43520, fnv: 0xc0adb427982b5ba5, every_host: true, from: 0x59d8, to: 0x59dc, words: &[0xBE830303] }, // PS_PBR_MATERIAL_CLEARCOAT_GLINTS_42ad1e50
    Code { len: 43648, fnv: 0x1ef41fbf2319e988, every_host: true, from: 0x5a80, to: 0x5a84, words: &[0xBE830303] }, // PS_PBR_MATERIAL_CLEARCOAT_GLINTS_GLOBAL_GLINTS_27310b67
    Code { len: 49792, fnv: 0x31785a68053e57d9, every_host: true, from: 0x6b74, to: 0x6b78, words: &[0xBE850305] }, // PS_PBR_MATERIAL_CLEARCOAT_GLINTS_UNDERWATER_d91a9f83
    Code { len: 43840, fnv: 0xfbca78c59ddf2cee, every_host: true, from: 0x5b38, to: 0x5b3c, words: &[0xBE830303] }, // PS_PBR_MATERIAL_CLEARCOAT_GLINTS_WETNESS_eeda3dd7
    Code { len: 37440, fnv: 0x0e30f238821db410, every_host: true, from: 0x4dc0, to: 0x4dc4, words: &[0xBE830303] }, // PS_PBR_MATERIAL_CLEARCOAT_GLOBAL_GLINTS_27310b67
    Code { len: 25088, fnv: 0xf673a3d479b92116, every_host: true, from: 0x2dc8, to: 0x2dcc, words: &[0xBE810301] }, // PS_PBR_MATERIAL_CLEARCOAT_IRIDESCENCE_42ad1e50
    Code { len: 39168, fnv: 0x4c2c2190497c2b0a, every_host: true, from: 0x5020, to: 0x5024, words: &[0xBE830303] }, // PS_PBR_MATERIAL_CLEARCOAT_IRIDESCENCE_GLOBAL_GLINTS_27310b67
    Code { len: 31488, fnv: 0x4d8e0c4d6d560dca, every_host: true, from: 0x3f88, to: 0x3f8c, words: &[0xBE830303] }, // PS_PBR_MATERIAL_CLEARCOAT_IRIDESCENCE_UNDERWATER_d91a9f83
    Code { len: 28672, fnv: 0x33d3a6b6e0412214, every_host: true, from: 0x3428, to: 0x342c, words: &[0xBE820302] }, // PS_PBR_MATERIAL_CLEARCOAT_IRIDESCENCE_WETNESS_eeda3dd7
    Code { len: 32192, fnv: 0x6b29df66cd7be50d, every_host: true, from: 0x3c58, to: 0x3c5c, words: &[0xBE810301] }, // PS_PBR_MATERIAL_CLEARCOAT_RADIAL_DIFFRACTION_42ad1e50
    Code { len: 46336, fnv: 0x2dc9ce51580f7439, every_host: true, from: 0x5efc, to: 0x5f00, words: &[0xBE840304] }, // PS_PBR_MATERIAL_CLEARCOAT_RADIAL_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 38336, fnv: 0x3627b3c487bd896e, every_host: true, from: 0x4e34, to: 0x4e38, words: &[0xBE840304] }, // PS_PBR_MATERIAL_CLEARCOAT_RADIAL_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 35712, fnv: 0xe3368fa1362382b1, every_host: true, from: 0x42e8, to: 0x42ec, words: &[0xBE830303] }, // PS_PBR_MATERIAL_CLEARCOAT_RADIAL_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 29760, fnv: 0xf9f1dfe0cd49f0b7, every_host: true, from: 0x3d10, to: 0x3d14, words: &[0xBE830303] }, // PS_PBR_MATERIAL_CLEARCOAT_UNDERWATER_d91a9f83
    Code { len: 27072, fnv: 0x741745b2c91a8dd2, every_host: true, from: 0x31e0, to: 0x31e4, words: &[0xBE820302] }, // PS_PBR_MATERIAL_CLEARCOAT_WETNESS_eeda3dd7
    Code { len: 26624, fnv: 0x12a77bd3807e2b54, every_host: true, from: 0x3148, to: 0x314c, words: &[0xBE830303] }, // PS_PBR_MATERIAL_DIFFRACTION_42ad1e50
    Code { len: 41664, fnv: 0x300d239be387f4c2, every_host: true, from: 0x5518, to: 0x551c, words: &[0xBE850305] }, // PS_PBR_MATERIAL_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 32960, fnv: 0xdf91239bde184d5f, every_host: true, from: 0x42fc, to: 0x4300, words: &[0xBE850305] }, // PS_PBR_MATERIAL_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 30208, fnv: 0x79e3c26a0ed6f40d, every_host: true, from: 0x378c, to: 0x3790, words: &[0xBE840304] }, // PS_PBR_MATERIAL_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 22080, fnv: 0x8ac79d217069565d, every_host: true, from: 0x27fc, to: 0x2800, words: &[0xBE820302] }, // PS_PBR_MATERIAL_EMISSIVE_42ad1e50
    Code { len: 25408, fnv: 0x2b69b6f2d33a1e02, every_host: true, from: 0x3140, to: 0x3144, words: &[0xBE820302] }, // PS_PBR_MATERIAL_EMISSIVE_DIFFRACTION_42ad1e50
    Code { len: 39424, fnv: 0xd284f78078e19a6c, every_host: true, from: 0x5388, to: 0x538c, words: &[0xBE840304] }, // PS_PBR_MATERIAL_EMISSIVE_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 31808, fnv: 0xc1bd79d0febeacef, every_host: true, from: 0x4320, to: 0x4324, words: &[0xBE840304] }, // PS_PBR_MATERIAL_EMISSIVE_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 29120, fnv: 0x10a194453e30e1be, every_host: true, from: 0x37ac, to: 0x37b0, words: &[0xBE830303] }, // PS_PBR_MATERIAL_EMISSIVE_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 37184, fnv: 0x0107b9e0d8047db2, every_host: true, from: 0x4c24, to: 0x4c28, words: &[0xBE840304] }, // PS_PBR_MATERIAL_EMISSIVE_GLOBAL_GLINTS_27310b67
    Code { len: 23552, fnv: 0x1c8e5b34b4af6eda, every_host: true, from: 0x2b30, to: 0x2b34, words: &[0xBE810301] }, // PS_PBR_MATERIAL_EMISSIVE_RETROREFLECTION_42ad1e50
    Code { len: 37696, fnv: 0x358a140cbd743e81, every_host: true, from: 0x4ddc, to: 0x4de0, words: &[0xBE830303] }, // PS_PBR_MATERIAL_EMISSIVE_RETROREFLECTION_GLOBAL_GLINTS_27310b67
    Code { len: 29632, fnv: 0x4c8464eef2982587, every_host: true, from: 0x3cc4, to: 0x3cc8, words: &[0xBE830303] }, // PS_PBR_MATERIAL_EMISSIVE_RETROREFLECTION_UNDERWATER_d91a9f83
    Code { len: 27264, fnv: 0x9e47c0c2718b297d, every_host: true, from: 0x3188, to: 0x318c, words: &[0xBE820302] }, // PS_PBR_MATERIAL_EMISSIVE_RETROREFLECTION_WETNESS_eeda3dd7
    Code { len: 28480, fnv: 0xf768e7b0c5606353, every_host: true, from: 0x3a10, to: 0x3a14, words: &[0xBE840304] }, // PS_PBR_MATERIAL_EMISSIVE_UNDERWATER_d91a9f83
    Code { len: 25728, fnv: 0xbb9c00a1b5cd87b9, every_host: true, from: 0x2e90, to: 0x2e94, words: &[0xBE830303] }, // PS_PBR_MATERIAL_EMISSIVE_WETNESS_eeda3dd7
    Code { len: 31168, fnv: 0xb64542ad6fd0dcc4, every_host: true, from: 0x3df0, to: 0x3df4, words: &[0xBE830303] }, // PS_PBR_MATERIAL_EYE_42ad1e50
    Code { len: 51328, fnv: 0x29736addc848dc1e, every_host: true, from: 0x6cf8, to: 0x6cfc, words: &[0xBE870307] }, // PS_PBR_MATERIAL_EYE_GLOBAL_GLINTS_27310b67
    Code { len: 34816, fnv: 0x2f065d63a324bd02, every_host: true, from: 0x41b8, to: 0x41bc, words: &[0xBE830303] }, // PS_PBR_MATERIAL_EYE_RETROREFLECTION_42ad1e50
    Code { len: 58112, fnv: 0xa2ff11720ee549cd, every_host: true, from: 0x7444, to: 0x7448, words: &[0xBE8B031E] }, // PS_PBR_MATERIAL_EYE_RETROREFLECTION_GLOBAL_GLINTS_27310b67
    Code { len: 41088, fnv: 0x13392c78652fb334, every_host: true, from: 0x536c, to: 0x5370, words: &[0xBE850305] }, // PS_PBR_MATERIAL_EYE_RETROREFLECTION_UNDERWATER_d91a9f83
    Code { len: 35136, fnv: 0x0af5913e8a04d5a8, every_host: true, from: 0x4300, to: 0x4304, words: &[0xBE830303] }, // PS_PBR_MATERIAL_EYE_RETROREFLECTION_WETNESS_eeda3dd7
    Code { len: 37504, fnv: 0xf76117ed4220109d, every_host: true, from: 0x4fe8, to: 0x4fec, words: &[0xBE850305] }, // PS_PBR_MATERIAL_EYE_UNDERWATER_d91a9f83
    Code { len: 31552, fnv: 0x73ac64b62816c15c, every_host: true, from: 0x3f48, to: 0x3f4c, words: &[0xBE830303] }, // PS_PBR_MATERIAL_EYE_WETNESS_eeda3dd7
    Code { len: 40128, fnv: 0x177d22efd8a88818, every_host: true, from: 0x5344, to: 0x5348, words: &[0xBE830303] }, // PS_PBR_MATERIAL_GLINTS_42ad1e50
    Code { len: 40320, fnv: 0x0e134c9ee18b8b6c, every_host: true, from: 0x53ec, to: 0x53f0, words: &[0xBE830303] }, // PS_PBR_MATERIAL_GLINTS_GLOBAL_GLINTS_27310b67
    Code { len: 46464, fnv: 0x68acbaf4efa9464e, every_host: true, from: 0x6524, to: 0x6528, words: &[0xBE850305] }, // PS_PBR_MATERIAL_GLINTS_UNDERWATER_d91a9f83
    Code { len: 40384, fnv: 0xb06d0b64a93c6224, every_host: true, from: 0x5464, to: 0x5468, words: &[0xBE830303] }, // PS_PBR_MATERIAL_GLINTS_WETNESS_eeda3dd7
    Code { len: 21760, fnv: 0xe1e05e40559b7683, every_host: true, from: 0x2bec, to: 0x2bf0, words: &[0xBE810301] }, // PS_PBR_MATERIAL_HAIR_42ad1e50
    Code { len: 23616, fnv: 0x105fd93d0d443d0a, every_host: true, from: 0x2ea8, to: 0x2eac, words: &[0xBE810301] }, // PS_PBR_MATERIAL_HAIR_GLOBAL_GLINTS_27310b67
    Code { len: 28096, fnv: 0xef7e8a8226c89f21, every_host: true, from: 0x3dbc, to: 0x3dc0, words: &[0xBE830303] }, // PS_PBR_MATERIAL_HAIR_UNDERWATER_d91a9f83
    Code { len: 23616, fnv: 0xc66556ce47f13ac2, every_host: true, from: 0x2e90, to: 0x2e94, words: &[0xBE820302] }, // PS_PBR_MATERIAL_HAIR_WETNESS_eeda3dd7
    Code { len: 22272, fnv: 0x4fe51f67b5ead755, every_host: true, from: 0x2734, to: 0x2738, words: &[0xBE810301] }, // PS_PBR_MATERIAL_HAZE_42ad1e50
    Code { len: 25728, fnv: 0x9d5988fdc59f4ada, every_host: true, from: 0x2d54, to: 0x2d58, words: &[0xBE820302] }, // PS_PBR_MATERIAL_HAZE_GLOBAL_GLINTS_27310b67
    Code { len: 28608, fnv: 0xa2c9b892a387f84d, every_host: true, from: 0x38d4, to: 0x38d8, words: &[0xBE830303] }, // PS_PBR_MATERIAL_HAZE_UNDERWATER_d91a9f83
    Code { len: 25792, fnv: 0x2c1ca0fa7235c9d4, every_host: true, from: 0x2d70, to: 0x2d74, words: &[0xBE820302] }, // PS_PBR_MATERIAL_HAZE_WETNESS_eeda3dd7
    Code { len: 23488, fnv: 0x3049a7540aedeb37, every_host: true, from: 0x29ac, to: 0x29b0, words: &[0xBE830303] }, // PS_PBR_MATERIAL_IRIDESCENCE_42ad1e50
    Code { len: 40000, fnv: 0x842b24147d469019, every_host: true, from: 0x4f78, to: 0x4f7c, words: &[0xBE850305] }, // PS_PBR_MATERIAL_IRIDESCENCE_GLOBAL_GLINTS_27310b67
    Code { len: 29888, fnv: 0x63c7671957ee7d48, every_host: true, from: 0x3b94, to: 0x3b98, words: &[0xBE850305] }, // PS_PBR_MATERIAL_IRIDESCENCE_UNDERWATER_d91a9f83
    Code { len: 28544, fnv: 0x383339d8c512e044, every_host: true, from: 0x31f0, to: 0x31f4, words: &[0xBE840304] }, // PS_PBR_MATERIAL_IRIDESCENCE_WETNESS_eeda3dd7
    Code { len: 26432, fnv: 0x9431cc1cea695686, every_host: true, from: 0x3010, to: 0x3014, words: &[0xBE830303] }, // PS_PBR_MATERIAL_RADIAL_DIFFRACTION_42ad1e50
    Code { len: 41344, fnv: 0x36b9e73c5195dc49, every_host: true, from: 0x5410, to: 0x5414, words: &[0xBE850305] }, // PS_PBR_MATERIAL_RADIAL_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 32640, fnv: 0x9ce088e47b3b07dc, every_host: true, from: 0x41cc, to: 0x41d0, words: &[0xBE850305] }, // PS_PBR_MATERIAL_RADIAL_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 30016, fnv: 0x076555ec0e371d6d, every_host: true, from: 0x3664, to: 0x3668, words: &[0xBE840304] }, // PS_PBR_MATERIAL_RADIAL_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 23040, fnv: 0x25b4d4bfef4c8a0e, every_host: true, from: 0x29f0, to: 0x29f4, words: &[0xBE810301] }, // PS_PBR_MATERIAL_RETROREFLECTION_42ad1e50
    Code { len: 28224, fnv: 0xd36d6594fa82659a, every_host: true, from: 0x32e8, to: 0x32ec, words: &[0xBE810301] }, // PS_PBR_MATERIAL_RETROREFLECTION_DIFFRACTION_42ad1e50
    Code { len: 42048, fnv: 0xe448211352e9412f, every_host: true, from: 0x5558, to: 0x555c, words: &[0xBE830303] }, // PS_PBR_MATERIAL_RETROREFLECTION_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 34176, fnv: 0x6a7b3e877eec9d51, every_host: true, from: 0x44bc, to: 0x44c0, words: &[0xBE830303] }, // PS_PBR_MATERIAL_RETROREFLECTION_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 31872, fnv: 0xbf9bb20fee2ad7ca, every_host: true, from: 0x394c, to: 0x3950, words: &[0xBE820302] }, // PS_PBR_MATERIAL_RETROREFLECTION_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 37184, fnv: 0x760f35d42299455c, every_host: true, from: 0x4ca0, to: 0x4ca4, words: &[0xBE830303] }, // PS_PBR_MATERIAL_RETROREFLECTION_GLOBAL_GLINTS_27310b67
    Code { len: 29312, fnv: 0xd9b89a60cc19cb48, every_host: true, from: 0x3ba0, to: 0x3ba4, words: &[0xBE830303] }, // PS_PBR_MATERIAL_RETROREFLECTION_UNDERWATER_d91a9f83
    Code { len: 26752, fnv: 0xfacd893c75a68203, every_host: true, from: 0x3070, to: 0x3074, words: &[0xBE820302] }, // PS_PBR_MATERIAL_RETROREFLECTION_WETNESS_eeda3dd7
    Code { len: 24384, fnv: 0xc395ce5008da32d6, every_host: true, from: 0x2dc4, to: 0x2dc8, words: &[0xBE830303] }, // PS_PBR_MATERIAL_SHEEN_42ad1e50
    Code { len: 25792, fnv: 0xbbafe403b0f50e4e, every_host: true, from: 0x32a4, to: 0x32a8, words: &[0xBE830303] }, // PS_PBR_MATERIAL_SHEEN_ANISOTROPY_42ad1e50
    Code { len: 40896, fnv: 0x5341b49c2ce0b7f0, every_host: true, from: 0x571c, to: 0x5720, words: &[0xBE850305] }, // PS_PBR_MATERIAL_SHEEN_ANISOTROPY_GLOBAL_GLINTS_27310b67
    Code { len: 26240, fnv: 0x80a11fa7ebf4deb9, every_host: true, from: 0x3428, to: 0x342c, words: &[0xBE830303] }, // PS_PBR_MATERIAL_SHEEN_ANISOTROPY_SSS_42ad1e50
    Code { len: 41728, fnv: 0xf81fde28b58871d9, every_host: true, from: 0x5944, to: 0x5948, words: &[0xBE840304] }, // PS_PBR_MATERIAL_SHEEN_ANISOTROPY_SSS_GLOBAL_GLINTS_27310b67
    Code { len: 32512, fnv: 0xbd98ba446515eff4, every_host: true, from: 0x45bc, to: 0x45c0, words: &[0xBE850305] }, // PS_PBR_MATERIAL_SHEEN_ANISOTROPY_SSS_UNDERWATER_d91a9f83
    Code { len: 29824, fnv: 0x6950430733a5c6ec, every_host: true, from: 0x3ac8, to: 0x3acc, words: &[0xBE840304] }, // PS_PBR_MATERIAL_SHEEN_ANISOTROPY_SSS_WETNESS_eeda3dd7
    Code { len: 31808, fnv: 0xe62539a71d1ba490, every_host: true, from: 0x4424, to: 0x4428, words: &[0xBE850305] }, // PS_PBR_MATERIAL_SHEEN_ANISOTROPY_UNDERWATER_d91a9f83
    Code { len: 29504, fnv: 0x2fb25a01775b7455, every_host: true, from: 0x3930, to: 0x3934, words: &[0xBE840304] }, // PS_PBR_MATERIAL_SHEEN_ANISOTROPY_WETNESS_eeda3dd7
    Code { len: 39424, fnv: 0xca464f69d88383f2, every_host: true, from: 0x5248, to: 0x524c, words: &[0xBE850305] }, // PS_PBR_MATERIAL_SHEEN_GLOBAL_GLINTS_27310b67
    Code { len: 26048, fnv: 0x4e81b3035e5970d6, every_host: true, from: 0x306c, to: 0x3070, words: &[0xBE830303] }, // PS_PBR_MATERIAL_SHEEN_IRIDESCENCE_42ad1e50
    Code { len: 41152, fnv: 0xe948b799550ff7f2, every_host: true, from: 0x54e8, to: 0x54ec, words: &[0xBE850305] }, // PS_PBR_MATERIAL_SHEEN_IRIDESCENCE_GLOBAL_GLINTS_27310b67
    Code { len: 32256, fnv: 0x80be1bff5c1fd7a4, every_host: true, from: 0x420c, to: 0x4210, words: &[0xBE850305] }, // PS_PBR_MATERIAL_SHEEN_IRIDESCENCE_UNDERWATER_d91a9f83
    Code { len: 29696, fnv: 0xac7cb81a1c3a3948, every_host: true, from: 0x36d8, to: 0x36dc, words: &[0xBE840304] }, // PS_PBR_MATERIAL_SHEEN_IRIDESCENCE_WETNESS_eeda3dd7
    Code { len: 30464, fnv: 0x1270e7fbfe5c3e29, every_host: true, from: 0x3f7c, to: 0x3f80, words: &[0xBE850305] }, // PS_PBR_MATERIAL_SHEEN_UNDERWATER_d91a9f83
    Code { len: 28160, fnv: 0x47bcf1a10696291f, every_host: true, from: 0x3468, to: 0x346c, words: &[0xBE840304] }, // PS_PBR_MATERIAL_SHEEN_WETNESS_eeda3dd7
    Code { len: 25408, fnv: 0x94d28a6754ef08c3, every_host: true, from: 0x30a4, to: 0x30a8, words: &[0xBE820302] }, // PS_PBR_MATERIAL_SKIN_42ad1e50
    Code { len: 28864, fnv: 0xd9aa69a4c8ab8898, every_host: true, from: 0x369c, to: 0x36a0, words: &[0xBE830303] }, // PS_PBR_MATERIAL_SKIN_GLOBAL_GLINTS_27310b67
    Code { len: 31744, fnv: 0x64091e46379b2f7d, every_host: true, from: 0x4274, to: 0x4278, words: &[0xBE840304] }, // PS_PBR_MATERIAL_SKIN_UNDERWATER_d91a9f83
    Code { len: 28992, fnv: 0x7d192e0836f775fc, every_host: true, from: 0x3700, to: 0x3704, words: &[0xBE830303] }, // PS_PBR_MATERIAL_SKIN_WETNESS_eeda3dd7
    Code { len: 20352, fnv: 0x4d0e7a7b58eb2120, every_host: true, from: 0x25f4, to: 0x25f8, words: &[0xBE810301] }, // PS_PBR_MATERIAL_STANDARD_42ad1e50
    Code { len: 34560, fnv: 0xe05a45d589190e1e, every_host: true, from: 0x48f4, to: 0x48f8, words: &[0xBE830303] }, // PS_PBR_MATERIAL_STANDARD_GLOBAL_GLINTS_27310b67
    Code { len: 26560, fnv: 0x92c158a0fee62cab, every_host: true, from: 0x37b0, to: 0x37b4, words: &[0xBE830303] }, // PS_PBR_MATERIAL_STANDARD_UNDERWATER_d91a9f83
    Code { len: 24064, fnv: 0xa2f5f45ce2adbbc4, every_host: true, from: 0x2c90, to: 0x2c94, words: &[0xBE820302] }, // PS_PBR_MATERIAL_STANDARD_WETNESS_eeda3dd7
    Code { len: 41024, fnv: 0xc069974734bcd39e, every_host: true, from: 0x5574, to: 0x5578, words: &[0xBE830303] }, // PS_PBR_MATERIAL_TERRAIN_GLINTS_42ad1e50
    Code { len: 41152, fnv: 0xc937aaa4c09c1df7, every_host: true, from: 0x5614, to: 0x5618, words: &[0xBE830303] }, // PS_PBR_MATERIAL_TERRAIN_GLINTS_GLOBAL_GLINTS_27310b67
    Code { len: 42240, fnv: 0x9c1f18a2ff497871, every_host: true, from: 0x5694, to: 0x5698, words: &[0xBE820302] }, // PS_PBR_MATERIAL_TERRAIN_GLINTS_TRANSLUCENCY_42ad1e50
    Code { len: 42432, fnv: 0x78dc7c55094bee9b, every_host: true, from: 0x5724, to: 0x5728, words: &[0xBE830303] }, // PS_PBR_MATERIAL_TERRAIN_GLINTS_TRANSLUCENCY_GLOBAL_GLINTS_27310b67
    Code { len: 48704, fnv: 0xbd0bc797af83bed1, every_host: true, from: 0x68a4, to: 0x68a8, words: &[0xBE840304] }, // PS_PBR_MATERIAL_TERRAIN_GLINTS_TRANSLUCENCY_UNDERWATER_d91a9f83
    Code { len: 42752, fnv: 0xc73b201c68f07d6f, every_host: true, from: 0x5814, to: 0x5818, words: &[0xBE820302] }, // PS_PBR_MATERIAL_TERRAIN_GLINTS_TRANSLUCENCY_WETNESS_eeda3dd7
    Code { len: 47104, fnv: 0xbacee20fdde43bb1, every_host: true, from: 0x66cc, to: 0x66d0, words: &[0xBE850305] }, // PS_PBR_MATERIAL_TERRAIN_GLINTS_UNDERWATER_d91a9f83
    Code { len: 41280, fnv: 0xd70ab536454d5225, every_host: true, from: 0x56c0, to: 0x56c4, words: &[0xBE830303] }, // PS_PBR_MATERIAL_TERRAIN_GLINTS_WETNESS_eeda3dd7
    Code { len: 21632, fnv: 0xd3b5b8bdc288ebaa, every_host: true, from: 0x272c, to: 0x2730, words: &[0xBE810301] }, // PS_PBR_MATERIAL_TRANSLUCENCY_42ad1e50
    Code { len: 35840, fnv: 0x03af72de8495ec5d, every_host: true, from: 0x49dc, to: 0x49e0, words: &[0xBE830303] }, // PS_PBR_MATERIAL_TRANSLUCENCY_GLOBAL_GLINTS_27310b67
    Code { len: 27904, fnv: 0xe1e5b920576d194a, every_host: true, from: 0x38e4, to: 0x38e8, words: &[0xBE830303] }, // PS_PBR_MATERIAL_TRANSLUCENCY_UNDERWATER_d91a9f83
    Code { len: 25344, fnv: 0x4fb7e79d190ba555, every_host: true, from: 0x2d98, to: 0x2d9c, words: &[0xBE820302] }, // PS_PBR_MATERIAL_TRANSLUCENCY_WETNESS_eeda3dd7
    // PS_BrightPass: the bloom at 0.35 of the title's, and of a pixel over four times the
    // picture's white (v4, its exposed brightness) no more than of one at four: lamps seen from
    // the shade are tens of times over it here and turned the ceiling round them white.
    // In place of the guard of v4 against zero, which the clamps do too.
    Code { len: 512, fnv: 0x938144f344e0cf1b, every_host: true, from: 0x128, to: 0x130, words: &[0xBF82_0015] }, // s_branch to the padding
    Code { len: 512, fnv: 0x938144f344e0cf1b, every_host: true, from: 0x180, to: 0x19c, words: &[
        0x0E06_06FF, 0x3EB3_3333, // v_mul_legacy_f32 v3, 0.35, v3
        0x7E0C_5504, // v_rcp_f32 v6, v4
        0xD507_8006, 0x0002_0CF6, // v_mul_legacy_f32 v6, 4.0, v6 clamp
        0x0E06_0706, // v_mul_legacy_f32 v3, v6, v3
        0xBF82_FFE5, // s_branch back
    ] },
    // PS_OutlinesRender: the line it draws round marked objects, at no strength.
    Code { len: 1856, fnv: 0x43a50a35d9ac8c84, every_host: true, from: 0x4e0, to: 0x4e4,
        words: &[0x7E1E_0280] }, // v_mov_b32 v15, 0 (v_mul_legacy_f32 v15, s7, v10)
    // CS_ApplyCombinedDeferred[AddFogMod]: haze = picture * transmittance + scattered light, the
    // last from the ray-marched images of it (the volume `clear_air` of larp-gpu's `ambient`
    // bounds is only what it falls back on). Without rays nothing holds the sky's light out of
    // the air under a bridge, in a garage or behind a wall: with nothing sunlit in view the
    // exposure opens and the whole picture is a white veil, figures black in it. The scattered
    // light is held to the surface's own by its distance: 0.12 of it at the eye, 0.18 at 20 m,
    // 1.1 at 80 m, 6 at 200 m. What a street or the horizon has is under that.
    // CS_ApplyCombinedDeferredAddFogMod
    Code { len: 6272, fnv: 0xcf8c9509a643b91c, every_host: true, from: 0x104, to: 0x108, words: &[0x7E30_0302] }, // v_mov_b32 v24, v2: the distance (for a s_waitcnt)
    Code { len: 6272, fnv: 0xcf8c9509a643b91c, every_host: true, from: 0x1760, to: 0x1768, words: &[0xBF82_0024] }, // s_branch to the padding
    Code { len: 6272, fnv: 0xcf8c9509a643b91c, every_host: true, from: 0x17f4, to: 0x1840, words: FOG_HELD },
    // CS_ApplyCombinedDeferred
    Code { len: 6272, fnv: 0x548e8f85db5f8d19, every_host: true, from: 0x104, to: 0x108, words: &[0x7E30_0302] }, // v_mov_b32 v24, v2: the distance (for a s_waitcnt)
    Code { len: 6272, fnv: 0x548e8f85db5f8d19, every_host: true, from: 0x1760, to: 0x1768, words: &[0xBF82_0024] }, // s_branch to the padding
    Code { len: 6272, fnv: 0x548e8f85db5f8d19, every_host: true, from: 0x17f4, to: 0x1840, words: FOG_HELD },
    // PS_*PBR_MATERIAL_*: a local light of nearly pure red (over four times its green and its
    // blue) at 0.4 of its strength. They are traffic lights and tail lights; no shadow holds them
    // back here, and a signal painted the front of the house behind it. The light's colour is a
    // row of four floats, s[a..a+2] times s[a+3]; after the last of those three products:
    //   s_max_u32 s[a+1], s[a+1], s[a+2]; s_add_u32 s[a+1], s[a+1], 0x01000000 (a float's 4x);
    //   s_cmp_gt_u32 s[a], s[a+1]; s_cselect_b32 s[a+1], 0.4, 1.0; the products by s[a+1].
    Code { len: 36736, fnv: 0xe44ec9f8cb6ebee1, every_host: true, from: 0x7f34, to: 0x7f3c, words: &[0xBF82_0406] }, // PS_MIRROR_PBR_MATERIAL_ANISOTROPY_5f34c83e
    Code { len: 36736, fnv: 0xe44ec9f8cb6ebee1, every_host: true, from: 0x8f50, to: 0x8f80, words: &[0xD507_0052, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EAE_AE05, 0x0EA6_A605, 0x0EA4_A405, 0xBF82_FBEF] },
    Code { len: 35776, fnv: 0xe2f7cbfa9311fd70, every_host: true, from: 0x7bc4, to: 0x7bcc, words: &[0xBF82_03F2] }, // PS_MIRROR_PBR_MATERIAL_BLURTRANSMISSION_5f34c83e
    Code { len: 35776, fnv: 0xe2f7cbfa9311fd70, every_host: true, from: 0x8b90, to: 0x8bc0, words: &[0xD507_004C, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EA2_A205, 0x0E9A_9A05, 0x0E98_9805, 0xBF82_FC03] },
    Code { len: 39104, fnv: 0xe1b819cd28e6e271, every_host: true, from: 0x8804, to: 0x880c, words: &[0xBF82_0422] }, // PS_MIRROR_PBR_MATERIAL_CLEARCOAT_5f34c83e
    Code { len: 39104, fnv: 0xe1b819cd28e6e271, every_host: true, from: 0x9890, to: 0x98c0, words: &[0xD507_0059, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EBC_BC05, 0x0EB4_B405, 0x0EB2_B205, 0xBF82_FBD3] },
    Code { len: 40128, fnv: 0x15b696400172f6a0, every_host: true, from: 0x8bcc, to: 0x8bd4, words: &[0xBF82_0430] }, // PS_MIRROR_PBR_MATERIAL_CLEARCOAT_ANISOTROPY_5f34c83e
    Code { len: 40128, fnv: 0x15b696400172f6a0, every_host: true, from: 0x9c90, to: 0x9cc0, words: &[0xD507_0061, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EC8_C805, 0x0EC4_C405, 0x0EC2_C205, 0xBF82_FBC5] },
    Code { len: 47616, fnv: 0xa38e33275527f562, every_host: true, from: 0x98a4, to: 0x98ac, words: &[0xBF82_084A] }, // PS_MIRROR_PBR_MATERIAL_CLEARCOAT_DIFFRACTION_5f34c83e
    Code { len: 47616, fnv: 0xa38e33275527f562, every_host: true, from: 0xb9d0, to: 0xba00, words: &[0xD507_0062, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED2_D211, 0x0EC6_C611, 0x0EC4_C411, 0xBF82_F7AB] },
    Code { len: 56256, fnv: 0x9658c8aa42280aa6, every_host: true, from: 0xb26c, to: 0xb274, words: &[0xBF82_0A48] }, // PS_MIRROR_PBR_MATERIAL_CLEARCOAT_GLINTS_5f34c83e
    Code { len: 56256, fnv: 0x9658c8aa42280aa6, every_host: true, from: 0xdb90, to: 0xdbc0, words: &[0xD507_0069, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EE0_E011, 0x0ED4_D411, 0x0ED2_D211, 0xBF82_F5AD] },
    Code { len: 40960, fnv: 0x96d424800db28ccd, every_host: true, from: 0x8d94, to: 0x8d9c, words: &[0xBF82_048E] }, // PS_MIRROR_PBR_MATERIAL_CLEARCOAT_IRIDESCENCE_5f34c83e
    Code { len: 40960, fnv: 0x96d424800db28ccd, every_host: true, from: 0x9fd0, to: 0xa000, words: &[0xD507_005F, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EC4_C405, 0x0EC2_C205, 0x0EBE_BE05, 0xBF82_FB67] },
    Code { len: 48128, fnv: 0x14cf4e3b1775268b, every_host: true, from: 0x9aa4, to: 0x9aac, words: &[0xBF82_084A] }, // PS_MIRROR_PBR_MATERIAL_CLEARCOAT_RADIAL_DIFFRACTION_5f34c83e
    Code { len: 48128, fnv: 0x14cf4e3b1775268b, every_host: true, from: 0xbbd0, to: 0xbc00, words: &[0xD507_0061, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ECC_CC11, 0x0EC6_C611, 0x0EC2_C211, 0xBF82_F7AB] },
    Code { len: 40448, fnv: 0x1c301446435d2ff2, every_host: true, from: 0x859c, to: 0x85a4, words: &[0xBF82_060C] }, // PS_MIRROR_PBR_MATERIAL_DIFFRACTION_5f34c83e
    Code { len: 40448, fnv: 0x1c301446435d2ff2, every_host: true, from: 0x9dd0, to: 0x9e00, words: &[0xD507_005B, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EC2_C211, 0x0EB8_B811, 0x0EB6_B611, 0xBF82_F9E9] },
    Code { len: 36160, fnv: 0x4fd16371cf7f05fc, every_host: true, from: 0x7d5c, to: 0x7d64, words: &[0xBF82_03EC] }, // PS_MIRROR_PBR_MATERIAL_EMISSIVE_5f34c83e
    Code { len: 36160, fnv: 0x4fd16371cf7f05fc, every_host: true, from: 0x8d10, to: 0x8d40, words: &[0xD507_004F, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EA8_A805, 0x0EA0_A005, 0x0E9E_9E05, 0xBF82_FC09] },
    Code { len: 39296, fnv: 0x28b292e7d75c12c7, every_host: true, from: 0x8944, to: 0x894c, words: &[0xBF82_0402] }, // PS_MIRROR_PBR_MATERIAL_EMISSIVE_DIFFRACTION_5f34c83e
    Code { len: 39296, fnv: 0x28b292e7d75c12c7, every_host: true, from: 0x9950, to: 0x9980, words: &[0xD507_005E, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EC0_C005, 0x0EBE_BE05, 0x0EBC_BC05, 0xBF82_FBF3] },
    Code { len: 36992, fnv: 0x5d96faff23aca11f, every_host: true, from: 0x7f6c, to: 0x7f74, words: &[0xBF82_0438] }, // PS_MIRROR_PBR_MATERIAL_EMISSIVE_RETROREFLECTION_5f34c83e
    Code { len: 36992, fnv: 0x5d96faff23aca11f, every_host: true, from: 0x9050, to: 0x9080, words: &[0xD507_0054, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EB2_B205, 0x0EAA_AA05, 0x0EA8_A805, 0xBF82_FBBD] },
    Code { len: 40704, fnv: 0x8a3a61c54455935f, every_host: true, from: 0x9164, to: 0x916c, words: &[0xBF82_035A] }, // PS_MIRROR_PBR_MATERIAL_EYE_5f34c83e
    Code { len: 40704, fnv: 0x8a3a61c54455935f, every_host: true, from: 0x9ed0, to: 0x9f00, words: &[0xD507_0070, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EE8_E805, 0x0EE2_E205, 0x0EE0_E005, 0xBF82_FC9B] },
    Code { len: 42688, fnv: 0xafab00249b59971f, every_host: true, from: 0x903c, to: 0x9044, words: &[0xBF82_0594] }, // PS_MIRROR_PBR_MATERIAL_EYE_RETROREFLECTION_5f34c83e
    Code { len: 42688, fnv: 0xafab00249b59971f, every_host: true, from: 0xa690, to: 0xa6c0, words: &[0xD507_0073, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EEC_EC05, 0x0EEA_EA05, 0x0EE6_E605, 0xBF82_FA61] },
    Code { len: 50880, fnv: 0xaa3ff0db0a1335db, every_host: true, from: 0x9f04, to: 0x9f0c, words: &[0xBF82_09E2] }, // PS_MIRROR_PBR_MATERIAL_GLINTS_5f34c83e
    Code { len: 50880, fnv: 0xaa3ff0db0a1335db, every_host: true, from: 0xc690, to: 0xc6c0, words: &[0xD507_005A, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EBC_BC05, 0x0EB6_B605, 0x0EB4_B405, 0xBF82_F613] },
    Code { len: 33856, fnv: 0x68a476d4169a12e2, every_host: true, from: 0x7500, to: 0x7508, words: &[0xBF82_03C3] }, // PS_MIRROR_PBR_MATERIAL_HAIR_5f34c83e
    Code { len: 33856, fnv: 0x68a476d4169a12e2, every_host: true, from: 0x8410, to: 0x8440, words: &[0xD507_0059, 0x0000_0E04, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EB2_B205, 0x0EB0_B005, 0x0EAE_AE05, 0xBF82_FC32] },
    Code { len: 36096, fnv: 0xc4f1632ea43cb470, every_host: true, from: 0x7dbc, to: 0x7dc4, words: &[0xBF82_03C4] }, // PS_MIRROR_PBR_MATERIAL_HAZE_5f34c83e
    Code { len: 36096, fnv: 0xc4f1632ea43cb470, every_host: true, from: 0x8cd0, to: 0x8d00, words: &[0xD507_0046, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0E96_9605, 0x0E8E_8E05, 0x0E8C_8C05, 0xBF82_FC31] },
    Code { len: 39232, fnv: 0xa98e4f9787092a41, every_host: true, from: 0x8574, to: 0x857c, words: &[0xBF82_04E6] }, // PS_MIRROR_PBR_MATERIAL_IRIDESCENCE_5f34c83e
    Code { len: 39232, fnv: 0xa98e4f9787092a41, every_host: true, from: 0x9910, to: 0x9940, words: &[0xD507_0050, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EAA_AA11, 0x0EA2_A211, 0x0EA0_A011, 0xBF82_FB0F] },
    Code { len: 40448, fnv: 0x65835570c1dc23ad, every_host: true, from: 0x85c4, to: 0x85cc, words: &[0xBF82_0602] }, // PS_MIRROR_PBR_MATERIAL_RADIAL_DIFFRACTION_5f34c83e
    Code { len: 40448, fnv: 0x65835570c1dc23ad, every_host: true, from: 0x9dd0, to: 0x9e00, words: &[0xD507_0052, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EB0_B011, 0x0EA6_A611, 0x0EA4_A411, 0xBF82_F9F3] },
    Code { len: 36736, fnv: 0xf90a96229d2a6a20, every_host: true, from: 0x7ea4, to: 0x7eac, words: &[0xBF82_042A] }, // PS_MIRROR_PBR_MATERIAL_RETROREFLECTION_5f34c83e
    Code { len: 36736, fnv: 0xf90a96229d2a6a20, every_host: true, from: 0x8f50, to: 0x8f80, words: &[0xD507_0051, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EAC_AC05, 0x0EA4_A405, 0x0EA2_A205, 0xBF82_FBCB] },
    Code { len: 41344, fnv: 0x2f0fd36cae4d1e47, every_host: true, from: 0x874c, to: 0x8754, words: &[0xBF82_0680] }, // PS_MIRROR_PBR_MATERIAL_RETROREFLECTION_DIFFRACTION_5f34c83e
    Code { len: 41344, fnv: 0x2f0fd36cae4d1e47, every_host: true, from: 0xa150, to: 0xa180, words: &[0xD507_0056, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EB6_B605, 0x0EAE_AE05, 0x0EAC_AC05, 0xBF82_F975] },
    Code { len: 39744, fnv: 0x76a7a5aa1d34a6b7, every_host: true, from: 0x8a14, to: 0x8a1c, words: &[0xBF82_043E] }, // PS_MIRROR_PBR_MATERIAL_SHEEN_5f34c83e
    Code { len: 39744, fnv: 0x76a7a5aa1d34a6b7, every_host: true, from: 0x9b10, to: 0x9b40, words: &[0xD507_0058, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EBA_BA05, 0x0EB2_B205, 0x0EB0_B005, 0xBF82_FBB7] },
    Code { len: 40896, fnv: 0x84bd54552f72b538, every_host: true, from: 0x8e4c, to: 0x8e54, words: &[0xBF82_0450] }, // PS_MIRROR_PBR_MATERIAL_SHEEN_ANISOTROPY_5f34c83e
    Code { len: 40896, fnv: 0x84bd54552f72b538, every_host: true, from: 0x9f90, to: 0x9fc0, words: &[0xD507_005E, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EC6_C605, 0x0EBE_BE05, 0x0EBC_BC05, 0xBF82_FBA5] },
    Code { len: 41472, fnv: 0x6659583432ab6ff8, every_host: true, from: 0x8f54, to: 0x8f5c, words: &[0xBF82_049E] }, // PS_MIRROR_PBR_MATERIAL_SHEEN_ANISOTROPY_SSS_5f34c83e
    Code { len: 41472, fnv: 0x6659583432ab6ff8, every_host: true, from: 0xa1d0, to: 0xa200, words: &[0xD507_0060, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0ECA_CA05, 0x0EC2_C205, 0x0EC0_C005, 0xBF82_FB57] },
    Code { len: 41536, fnv: 0x02df88e3924c8504, every_host: true, from: 0x8f1c, to: 0x8f24, words: &[0xBF82_04BC] }, // PS_MIRROR_PBR_MATERIAL_SHEEN_IRIDESCENCE_5f34c83e
    Code { len: 41536, fnv: 0x02df88e3924c8504, every_host: true, from: 0xa210, to: 0xa240, words: &[0xD507_0055, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EB4_B405, 0x0EAC_AC05, 0x0EAA_AA05, 0xBF82_FB39] },
    Code { len: 35584, fnv: 0x9233b17677bcb050, every_host: true, from: 0x7b0c, to: 0x7b14, words: &[0xBF82_03F0] }, // PS_MIRROR_PBR_MATERIAL_SKIN_5f34c83e
    Code { len: 35584, fnv: 0x9233b17677bcb050, every_host: true, from: 0x8ad0, to: 0x8b00, words: &[0xD507_004D, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0E9E_9E05, 0x0E9C_9C05, 0x0E9A_9A05, 0xBF82_FC05] },
    Code { len: 34496, fnv: 0x445391341bc98a25, every_host: true, from: 0x776c, to: 0x7774, words: &[0xBF82_03C8] }, // PS_MIRROR_PBR_MATERIAL_STANDARD_5f34c83e
    Code { len: 34496, fnv: 0x445391341bc98a25, every_host: true, from: 0x8690, to: 0x86c0, words: &[0xD507_0049, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0E9C_9C05, 0x0E94_9405, 0x0E92_9205, 0xBF82_FC2D] },
    Code { len: 51712, fnv: 0x793b55894a43b5fb, every_host: true, from: 0xa154, to: 0xa15c, words: &[0xBF82_0A1E] }, // PS_MIRROR_PBR_MATERIAL_TERRAIN_GLINTS_5f34c83e
    Code { len: 51712, fnv: 0x793b55894a43b5fb, every_host: true, from: 0xc9d0, to: 0xca00, words: &[0xD507_005C, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EC0_C005, 0x0EBA_BA05, 0x0EB8_B805, 0xBF82_F5D7] },
    Code { len: 53184, fnv: 0x6db06721e0b5392c, every_host: true, from: 0xa66c, to: 0xa674, words: &[0xBF82_0A48] }, // PS_MIRROR_PBR_MATERIAL_TERRAIN_GLINTS_TRANSLUCENCY_5f34c83e
    Code { len: 53184, fnv: 0x6db06721e0b5392c, every_host: true, from: 0xcf90, to: 0xcfc0, words: &[0xD507_005D, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EC8_C805, 0x0EBC_BC05, 0x0EBA_BA05, 0xBF82_F5AD] },
    Code { len: 35776, fnv: 0x7e4ba72d8ce4579f, every_host: true, from: 0x7be4, to: 0x7bec, words: &[0xBF82_03EA] }, // PS_MIRROR_PBR_MATERIAL_TRANSLUCENCY_5f34c83e
    Code { len: 35776, fnv: 0x7e4ba72d8ce4579f, every_host: true, from: 0x8b90, to: 0x8bc0, words: &[0xD507_004D, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EA4_A405, 0x0E9C_9C05, 0x0E9A_9A05, 0xBF82_FC0B] },
    Code { len: 19072, fnv: 0x1a951e65487620f1, every_host: true, from: 0x3bc8, to: 0x3bd0, words: &[0xBF82_03A1] }, // PS_NoDir_PBR_MATERIAL_ANISOTROPY_42ad1e50
    Code { len: 19072, fnv: 0x1a951e65487620f1, every_host: true, from: 0x4a50, to: 0x4a80, words: &[0xD507_0072, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED8_D811, 0x0EE2_E211, 0x0EE4_E411, 0xBF82_FC54] },
    Code { len: 30016, fnv: 0x59f2f09bae87f744, every_host: true, from: 0x538c, to: 0x5394, words: &[0xBF82_0860] }, // PS_NoDir_PBR_MATERIAL_ANISOTROPY_GLOBAL_GLINTS_27310b67
    Code { len: 30016, fnv: 0x59f2f09bae87f744, every_host: true, from: 0x7510, to: 0x7540, words: &[0xD507_0075, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EDC_DC11, 0x0EE8_E811, 0x0EEA_EA11, 0xBF82_F795] },
    Code { len: 23616, fnv: 0x828d1e92d80cfea5, every_host: true, from: 0x4704, to: 0x470c, words: &[0xBF82_0542] }, // PS_NoDir_PBR_MATERIAL_ANISOTROPY_UNDERWATER_d91a9f83
    Code { len: 23616, fnv: 0x828d1e92d80cfea5, every_host: true, from: 0x5c10, to: 0x5c40, words: &[0xD507_0078, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EEA_EA05, 0x0EEE_EE05, 0x0EF0_F005, 0xBF82_FAB3] },
    Code { len: 22144, fnv: 0x2d36b6a00f3ba473, every_host: true, from: 0x4464, to: 0x446c, words: &[0xBF82_047A] }, // PS_NoDir_PBR_MATERIAL_ANISOTROPY_WETNESS_eeda3dd7
    Code { len: 22144, fnv: 0x2d36b6a00f3ba473, every_host: true, from: 0x5650, to: 0x5680, words: &[0xD507_0085, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EFE_FE05, 0x0F09_0805, 0x0F0B_0A05, 0xBF82_FB7B] },
    Code { len: 20928, fnv: 0xf7e268a291c01c72, every_host: true, from: 0x39a8, to: 0x39b0, words: &[0xBF82_05F9] }, // PS_NoDir_PBR_MATERIAL_BLURTRANSMISSION_42ad1e50
    Code { len: 20928, fnv: 0xf7e268a291c01c72, every_host: true, from: 0x5190, to: 0x51c0, words: &[0xD507_0069, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ECC_CC11, 0x0ED0_D011, 0x0ED2_D211, 0xBF82_F9FC] },
    Code { len: 31872, fnv: 0x2e935ed190502b25, every_host: true, from: 0x517c, to: 0x5184, words: &[0xBF82_0AB4] }, // PS_NoDir_PBR_MATERIAL_BLURTRANSMISSION_GLOBAL_GLINTS_27310b67
    Code { len: 31872, fnv: 0x2e935ed190502b25, every_host: true, from: 0x7c50, to: 0x7c80, words: &[0xD507_007A, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EF8_F811, 0x0EF6_F611, 0x0EF4_F411, 0xBF82_F541] },
    Code { len: 25280, fnv: 0x32248033576b411d, every_host: true, from: 0x4404, to: 0x440c, words: &[0xBF82_07A2] }, // PS_NoDir_PBR_MATERIAL_BLURTRANSMISSION_UNDERWATER_d91a9f83
    Code { len: 25280, fnv: 0x32248033576b411d, every_host: true, from: 0x6290, to: 0x62c0, words: &[0xD507_006B, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0ECC_CC05, 0x0ED4_D405, 0x0ED6_D605, 0xBF82_F853] },
    Code { len: 24000, fnv: 0xad9ff60956e553ce, every_host: true, from: 0x4254, to: 0x425c, words: &[0xBF82_06CE] }, // PS_NoDir_PBR_MATERIAL_BLURTRANSMISSION_WETNESS_eeda3dd7
    Code { len: 24000, fnv: 0xad9ff60956e553ce, every_host: true, from: 0x5d90, to: 0x5dc0, words: &[0xD507_007B, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EEA_EA05, 0x0EF4_F405, 0x0EF6_F605, 0xBF82_F927] },
    Code { len: 19520, fnv: 0x1ed4402a6bf28fff, every_host: true, from: 0x3b98, to: 0x3ba0, words: &[0xBF82_041D] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_42ad1e50
    Code { len: 19520, fnv: 0x1ed4402a6bf28fff, every_host: true, from: 0x4c10, to: 0x4c40, words: &[0xD507_006E, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EC8_C811, 0x0EDA_DA11, 0x0EDC_DC11, 0xBF82_FBD8] },
    Code { len: 20160, fnv: 0x0d865977adbcb475, every_host: true, from: 0x3dc0, to: 0x3dc8, words: &[0xBF82_0433] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_ANISOTROPY_42ad1e50
    Code { len: 20160, fnv: 0x0d865977adbcb475, every_host: true, from: 0x4e90, to: 0x4ec0, words: &[0xD507_007F, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EEE_EE11, 0x0EFC_FC11, 0x0EFE_FE11, 0xBF82_FBC2] },
    Code { len: 30592, fnv: 0x395f05843220036c, every_host: true, from: 0x5678, to: 0x5680, words: &[0xBF82_0835] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_ANISOTROPY_GLOBAL_GLINTS_27310b67
    Code { len: 30592, fnv: 0x395f05843220036c, every_host: true, from: 0x7750, to: 0x7780, words: &[0xD507_009C, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0F33_3205, 0x0F37_3605, 0x0F39_3805, 0xBF82_F7C0] },
    Code { len: 24640, fnv: 0x47c174bbd1ba3d59, every_host: true, from: 0x4898, to: 0x48a0, words: &[0xBF82_05DD] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_ANISOTROPY_UNDERWATER_d91a9f83
    Code { len: 24640, fnv: 0x47c174bbd1ba3d59, every_host: true, from: 0x6010, to: 0x6040, words: &[0xD507_0084, 0x0000_4E26, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0F03_0225, 0x0F07_0625, 0x0F09_0825, 0xBF82_FA18] },
    Code { len: 23168, fnv: 0x134cd8918d037ae2, every_host: true, from: 0x4674, to: 0x467c, words: &[0xBF82_04F6] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_ANISOTROPY_WETNESS_eeda3dd7
    Code { len: 23168, fnv: 0x134cd8918d037ae2, every_host: true, from: 0x5a50, to: 0x5a80, words: &[0xD507_0093, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0F15_1405, 0x0F25_2405, 0x0F27_2605, 0xBF82_FAFF] },
    Code { len: 23552, fnv: 0xa7faf77f079ac446, every_host: true, from: 0x3a60, to: 0x3a68, words: &[0xBF82_085B] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_DIFFRACTION_42ad1e50
    Code { len: 23552, fnv: 0xa7faf77f079ac446, every_host: true, from: 0x5bd0, to: 0x5c00, words: &[0xD507_006B, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EE6_E611, 0x0EEA_EA11, 0x0ED6_D611, 0xBF82_F79A] },
    Code { len: 33856, fnv: 0x43f281dab2e6bfb8, every_host: true, from: 0x5238, to: 0x5240, words: &[0xBF82_0C75] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 33856, fnv: 0x43f281dab2e6bfb8, every_host: true, from: 0x8410, to: 0x8440, words: &[0xD507_0091, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0F09_0811, 0x0F21_2011, 0x0F23_2211, 0xBF82_F380] },
    Code { len: 27968, fnv: 0x6bfe1097ddcf2d2a, every_host: true, from: 0x44d8, to: 0x44e0, words: &[0xBF82_0A0D] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 27968, fnv: 0x6bfe1097ddcf2d2a, every_host: true, from: 0x6d10, to: 0x6d40, words: &[0xD507_007C, 0x0000_562A, 0x84A9_2A29, 0x8029_FF29, 0x0100_0000, 0xBF08_2928, 0x8529_F2FF, 0x3ECC_CCCD, 0x0EDC_DC29, 0x0EF6_F629, 0x0EF8_F829, 0xBF82_F5E8] },
    Code { len: 26496, fnv: 0xaaf64e6f89d6fc76, every_host: true, from: 0x42a0, to: 0x42a8, words: &[0xBF82_092B] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 26496, fnv: 0xaaf64e6f89d6fc76, every_host: true, from: 0x6750, to: 0x6780, words: &[0xD507_0082, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EF8_F811, 0x0F01_0011, 0x0F05_0411, 0xBF82_F6CA] },
    Code { len: 32896, fnv: 0xa902f97247ff12d7, every_host: true, from: 0x5438, to: 0x5440, words: &[0xBF82_0B05] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_GLINTS_42ad1e50
    Code { len: 32896, fnv: 0xa902f97247ff12d7, every_host: true, from: 0x8050, to: 0x8080, words: &[0xD507_006B, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0ED2_D205, 0x0ED4_D405, 0x0ED6_D605, 0xBF82_F4F0] },
    Code { len: 33024, fnv: 0x7ec76ffc96b6f478, every_host: true, from: 0x54e0, to: 0x54e8, words: &[0xBF82_0AFB] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_GLINTS_GLOBAL_GLINTS_27310b67
    Code { len: 33024, fnv: 0x7ec76ffc96b6f478, every_host: true, from: 0x80d0, to: 0x8100, words: &[0xD507_006B, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0ED2_D205, 0x0ED4_D405, 0x0ED6_D605, 0xBF82_F4FA] },
    Code { len: 37504, fnv: 0xb64b4160ca87d35d, every_host: true, from: 0x5f48, to: 0x5f50, words: &[0xBF82_0CC1] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_GLINTS_UNDERWATER_d91a9f83
    Code { len: 37504, fnv: 0xb64b4160ca87d35d, every_host: true, from: 0x9250, to: 0x9280, words: &[0xD507_0084, 0x0000_4E26, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0EDE_DE25, 0x0EFA_FA25, 0x0F09_0825, 0xBF82_F334] },
    Code { len: 33216, fnv: 0x01fced9e9a38cb06, every_host: true, from: 0x5560, to: 0x5568, words: &[0xBF82_0B0B] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_GLINTS_WETNESS_eeda3dd7
    Code { len: 33216, fnv: 0x01fced9e9a38cb06, every_host: true, from: 0x8190, to: 0x81c0, words: &[0xD507_0071, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EDE_DE11, 0x0EE0_E011, 0x0EE2_E211, 0xBF82_F4EA] },
    Code { len: 29824, fnv: 0x74ea7b037b61b673, every_host: true, from: 0x53c8, to: 0x53d0, words: &[0xBF82_0821] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_GLOBAL_GLINTS_27310b67
    Code { len: 29824, fnv: 0x74ea7b037b61b673, every_host: true, from: 0x7450, to: 0x7480, words: &[0xD507_0081, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EEE_EE05, 0x0EF0_F005, 0x0F03_0205, 0xBF82_F7D4] },
    Code { len: 20736, fnv: 0xad91cff647f89cda, every_host: true, from: 0x3c38, to: 0x3c40, words: &[0xBF82_0525] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_IRIDESCENCE_42ad1e50
    Code { len: 20736, fnv: 0xad91cff647f89cda, every_host: true, from: 0x50d0, to: 0x5100, words: &[0xD507_0074, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EE2_E211, 0x0EE6_E611, 0x0EE8_E811, 0xBF82_FAD0] },
    Code { len: 31040, fnv: 0x6b9b15363ee85e82, every_host: true, from: 0x5438, to: 0x5440, words: &[0xBF82_0935] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_IRIDESCENCE_GLOBAL_GLINTS_27310b67
    Code { len: 31040, fnv: 0x6b9b15363ee85e82, every_host: true, from: 0x7910, to: 0x7940, words: &[0xD507_0085, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EF8_F805, 0x0EFA_FA05, 0x0F0B_0A05, 0xBF82_F6C0] },
    Code { len: 25280, fnv: 0x329ab2a5ecddcd64, every_host: true, from: 0x474c, to: 0x4754, words: &[0xBF82_06D0] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_IRIDESCENCE_UNDERWATER_d91a9f83
    Code { len: 25280, fnv: 0x329ab2a5ecddcd64, every_host: true, from: 0x6290, to: 0x62c0, words: &[0xD507_0077, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EE8_E805, 0x0EEC_EC05, 0x0EEE_EE05, 0xBF82_F925] },
    Code { len: 23808, fnv: 0x187fb3a14fc98d33, every_host: true, from: 0x451c, to: 0x4524, words: &[0xBF82_05EC] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_IRIDESCENCE_WETNESS_eeda3dd7
    Code { len: 23808, fnv: 0x187fb3a14fc98d33, every_host: true, from: 0x5cd0, to: 0x5d00, words: &[0xD507_0087, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0F09_0805, 0x0F0D_0C05, 0x0F0F_0E05, 0xBF82_FA09] },
    Code { len: 24064, fnv: 0xec96a6edb13aefd3, every_host: true, from: 0x3c78, to: 0x3c80, words: &[0xBF82_0855] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_RADIAL_DIFFRACTION_42ad1e50
    Code { len: 24064, fnv: 0xec96a6edb13aefd3, every_host: true, from: 0x5dd0, to: 0x5e00, words: &[0xD507_0077, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EDA_DA11, 0x0EDE_DE11, 0x0EEE_EE11, 0xBF82_F7A0] },
    Code { len: 34432, fnv: 0x717959f260959bb4, every_host: true, from: 0x5488, to: 0x5490, words: &[0xBF82_0C71] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_RADIAL_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 34432, fnv: 0x717959f260959bb4, every_host: true, from: 0x8650, to: 0x8680, words: &[0xD507_0082, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0F01_0011, 0x0F03_0211, 0x0F05_0411, 0xBF82_F384] },
    Code { len: 28416, fnv: 0xa4bdd1f76a033537, every_host: true, from: 0x46d8, to: 0x46e0, words: &[0xBF82_09FD] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_RADIAL_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 28416, fnv: 0xa4bdd1f76a033537, every_host: true, from: 0x6ed0, to: 0x6f00, words: &[0xD507_0072, 0x0000_562A, 0x84A9_2A29, 0x8029_FF29, 0x0100_0000, 0xBF08_2928, 0x8529_F2FF, 0x3ECC_CCCD, 0x0EDA_DA29, 0x0EDC_DC29, 0x0EE4_E429, 0xBF82_F5F8] },
    Code { len: 27008, fnv: 0x1eb1e8ecffeec638, every_host: true, from: 0x44a0, to: 0x44a8, words: &[0xBF82_092B] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_RADIAL_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 27008, fnv: 0x1eb1e8ecffeec638, every_host: true, from: 0x6950, to: 0x6980, words: &[0xD507_0080, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED4_D411, 0x0EFE_FE11, 0x0F01_0011, 0xBF82_F6CA] },
    Code { len: 24128, fnv: 0x8879d4d106172271, every_host: true, from: 0x46c4, to: 0x46cc, words: &[0xBF82_05D2] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_UNDERWATER_d91a9f83
    Code { len: 24128, fnv: 0x8879d4d106172271, every_host: true, from: 0x5e10, to: 0x5e40, words: &[0xD507_0074, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EE2_E205, 0x0EE6_E605, 0x0EE8_E805, 0xBF82_FA23] },
    Code { len: 22656, fnv: 0x414391764bd69249, every_host: true, from: 0x44bc, to: 0x44c4, words: &[0xBF82_04E4] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_WETNESS_eeda3dd7
    Code { len: 22656, fnv: 0x414391764bd69249, every_host: true, from: 0x5850, to: 0x5880, words: &[0xD507_0082, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EF2_F205, 0x0F03_0205, 0x0F05_0405, 0xBF82_FB11] },
    Code { len: 20928, fnv: 0xaa9011846b3bc20e, every_host: true, from: 0x3af0, to: 0x3af8, words: &[0xBF82_05A7] }, // PS_NoDir_PBR_MATERIAL_DIFFRACTION_42ad1e50
    Code { len: 20928, fnv: 0xaa9011846b3bc20e, every_host: true, from: 0x5190, to: 0x51c0, words: &[0xD507_006C, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ECC_CC11, 0x0ED6_D611, 0x0ED8_D811, 0xBF82_FA4E] },
    Code { len: 31872, fnv: 0xb6f3e5feb1792249, every_host: true, from: 0x52cc, to: 0x52d4, words: &[0xBF82_0A60] }, // PS_NoDir_PBR_MATERIAL_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 31872, fnv: 0xb6f3e5feb1792249, every_host: true, from: 0x7c50, to: 0x7c80, words: &[0xD507_007F, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EDA_DA11, 0x0EDC_DC11, 0x0EFE_FE11, 0xBF82_F595] },
    Code { len: 25472, fnv: 0x3725471ee8f3252b, every_host: true, from: 0x45d4, to: 0x45dc, words: &[0xBF82_075E] }, // PS_NoDir_PBR_MATERIAL_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 25472, fnv: 0x3725471ee8f3252b, every_host: true, from: 0x6350, to: 0x6380, words: &[0xD507_0075, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EE4_E405, 0x0EE8_E805, 0x0EEA_EA05, 0xBF82_F897] },
    Code { len: 24064, fnv: 0xa20054f7a49e1623, every_host: true, from: 0x4380, to: 0x4388, words: &[0xBF82_0693] }, // PS_NoDir_PBR_MATERIAL_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 24064, fnv: 0xa20054f7a49e1623, every_host: true, from: 0x5dd0, to: 0x5e00, words: &[0xD507_0084, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EF0_F011, 0x0F07_0611, 0x0F09_0811, 0xBF82_F962] },
    Code { len: 18560, fnv: 0x29e60ae3a3d798ba, every_host: true, from: 0x3a20, to: 0x3a28, words: &[0xBF82_038B] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_42ad1e50
    Code { len: 18560, fnv: 0x29e60ae3a3d798ba, every_host: true, from: 0x4850, to: 0x4880, words: &[0xD507_0064, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EBC_BC11, 0x0EC6_C611, 0x0EC8_C811, 0xBF82_FC6A] },
    Code { len: 19840, fnv: 0xd9a6276d971a0284, every_host: true, from: 0x3768, to: 0x3770, words: &[0xBF82_0579] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_DIFFRACTION_42ad1e50
    Code { len: 19840, fnv: 0xd9a6276d971a0284, every_host: true, from: 0x4d50, to: 0x4d80, words: &[0xD507_0067, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EC4_C411, 0x0ECC_CC11, 0x0ECE_CE11, 0xBF82_FA7C] },
    Code { len: 30080, fnv: 0xc441e0906ffa5451, every_host: true, from: 0x4f08, to: 0x4f10, words: &[0xBF82_0991] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 30080, fnv: 0xc441e0906ffa5451, every_host: true, from: 0x7550, to: 0x7580, words: &[0xD507_007C, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED8_D811, 0x0EDC_DC11, 0x0EF8_F811, 0xBF82_F664] },
    Code { len: 24512, fnv: 0x35a0ca20a088cb75, every_host: true, from: 0x42b4, to: 0x42bc, words: &[0xBF82_0736] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 24512, fnv: 0x35a0ca20a088cb75, every_host: true, from: 0x5f90, to: 0x5fc0, words: &[0xD507_006F, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0ED4_D405, 0x0ED6_D605, 0x0EDE_DE05, 0xBF82_F8BF] },
    Code { len: 23040, fnv: 0xaac842ae83dfacfd, every_host: true, from: 0x3fe8, to: 0x3ff0, words: &[0xBF82_0679] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 23040, fnv: 0xaac842ae83dfacfd, every_host: true, from: 0x59d0, to: 0x5a00, words: &[0xD507_007D, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EEC_EC11, 0x0EF6_F611, 0x0EFA_FA11, 0xBF82_F97C] },
    Code { len: 29568, fnv: 0xf8c3eb1be412c75e, every_host: true, from: 0x5244, to: 0x524c, words: &[0xBF82_0842] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_GLOBAL_GLINTS_27310b67
    Code { len: 29568, fnv: 0xf8c3eb1be412c75e, every_host: true, from: 0x7350, to: 0x7380, words: &[0xD507_0074, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EEC_EC11, 0x0EEA_EA11, 0x0EE8_E811, 0xBF82_F7B3] },
    Code { len: 19584, fnv: 0x71f9e0e6e58179a4, every_host: true, from: 0x3a68, to: 0x3a70, words: &[0xBF82_0479] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_RETROREFLECTION_42ad1e50
    Code { len: 19584, fnv: 0x71f9e0e6e58179a4, every_host: true, from: 0x4c50, to: 0x4c80, words: &[0xD507_006A, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EC8_C811, 0x0ECC_CC11, 0x0ED4_D411, 0xBF82_FB7C] },
    Code { len: 29888, fnv: 0xb34bc11476f3ac2c, every_host: true, from: 0x5230, to: 0x5238, words: &[0xBF82_0897] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_RETROREFLECTION_GLOBAL_GLINTS_27310b67
    Code { len: 29888, fnv: 0xb34bc11476f3ac2c, every_host: true, from: 0x7490, to: 0x74c0, words: &[0xD507_0080, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EEE_EE11, 0x0EF2_F211, 0x0F01_0011, 0xBF82_F75E] },
    Code { len: 23872, fnv: 0x0c4261c82e0fc0aa, every_host: true, from: 0x44b8, to: 0x44c0, words: &[0xBF82_0615] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_RETROREFLECTION_UNDERWATER_d91a9f83
    Code { len: 23872, fnv: 0x0c4261c82e0fc0aa, every_host: true, from: 0x5d10, to: 0x5d40, words: &[0xD507_0069, 0x0000_4E26, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0ECE_CE25, 0x0ED0_D025, 0x0ED2_D225, 0xBF82_F9E0] },
    Code { len: 22720, fnv: 0xedb103dc43b25042, every_host: true, from: 0x4358, to: 0x4360, words: &[0xBF82_054D] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_RETROREFLECTION_WETNESS_eeda3dd7
    Code { len: 22720, fnv: 0xedb103dc43b25042, every_host: true, from: 0x5890, to: 0x58c0, words: &[0xD507_0079, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EEC_EC11, 0x0EF0_F011, 0x0EF2_F211, 0xBF82_FAA8] },
    Code { len: 23168, fnv: 0x3268a92bca690772, every_host: true, from: 0x457c, to: 0x4584, words: &[0xBF82_0534] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_UNDERWATER_d91a9f83
    Code { len: 23168, fnv: 0x3268a92bca690772, every_host: true, from: 0x5a50, to: 0x5a80, words: &[0xD507_006A, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0ECE_CE05, 0x0ED2_D205, 0x0ED4_D405, 0xBF82_FAC1] },
    Code { len: 21696, fnv: 0xf094ea7e7f228e36, every_host: true, from: 0x4304, to: 0x430c, words: &[0xBF82_0462] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_WETNESS_eeda3dd7
    Code { len: 21696, fnv: 0xf094ea7e7f228e36, every_host: true, from: 0x5490, to: 0x54c0, words: &[0xD507_0077, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EE2_E205, 0x0EEC_EC05, 0x0EEE_EE05, 0xBF82_FB93] },
    Code { len: 25856, fnv: 0x84323ef9249bda93, every_host: true, from: 0x4c3c, to: 0x4c44, words: &[0xBF82_0624] }, // PS_NoDir_PBR_MATERIAL_EYE_42ad1e50
    Code { len: 25856, fnv: 0x84323ef9249bda93, every_host: true, from: 0x64d0, to: 0x6500, words: &[0xD507_0098, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0F2D_2C05, 0x0F2F_2E05, 0x0F31_3005, 0xBF82_F9D1] },
    Code { len: 40896, fnv: 0x82b7d3fc4393fc53, every_host: true, from: 0x6d34, to: 0x6d3c, words: &[0xBF82_0C96] }, // PS_NoDir_PBR_MATERIAL_EYE_GLOBAL_GLINTS_27310b67
    Code { len: 40896, fnv: 0x82b7d3fc4393fc53, every_host: true, from: 0x9f90, to: 0x9fc0, words: &[0xD507_00BB, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0F81_8011, 0x0F7F_7E11, 0x0F77_7611, 0xBF82_F35F] },
    Code { len: 28928, fnv: 0x5211ad35a9011e45, every_host: true, from: 0x50bc, to: 0x50c4, words: &[0xBF82_0804] }, // PS_NoDir_PBR_MATERIAL_EYE_RETROREFLECTION_42ad1e50
    Code { len: 28928, fnv: 0x5211ad35a9011e45, every_host: true, from: 0x70d0, to: 0x7100, words: &[0xD507_009D, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0F37_3605, 0x0F39_3805, 0x0F3B_3A05, 0xBF82_F7F1] },
    Code { len: 46272, fnv: 0x1facce8aabafac10, every_host: true, from: 0x72d0, to: 0x72d8, words: &[0xBF82_106F] }, // PS_NoDir_PBR_MATERIAL_EYE_RETROREFLECTION_GLOBAL_GLINTS_27310b67
    Code { len: 46272, fnv: 0x1facce8aabafac10, every_host: true, from: 0xb490, to: 0xb4c0, words: &[0xD507_00C7, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0F6D_6C11, 0x0F87_8611, 0x0F8F_8E11, 0xBF82_EF86] },
    Code { len: 33472, fnv: 0x994d695414c47f7a, every_host: true, from: 0x5bac, to: 0x5bb4, words: &[0xBF82_09B8] }, // PS_NoDir_PBR_MATERIAL_EYE_RETROREFLECTION_UNDERWATER_d91a9f83
    Code { len: 33472, fnv: 0x994d695414c47f7a, every_host: true, from: 0x8290, to: 0x82c0, words: &[0xD507_00AE, 0x0000_562A, 0x84A9_2A29, 0x8029_FF29, 0x0100_0000, 0xBF08_2928, 0x8529_F2FF, 0x3ECC_CCCD, 0x0F51_5029, 0x0F5B_5A29, 0x0F5D_5C29, 0xBF82_F63D] },
    Code { len: 29248, fnv: 0x2eaf53b66d4f1e52, every_host: true, from: 0x520c, to: 0x5214, words: &[0xBF82_0800] }, // PS_NoDir_PBR_MATERIAL_EYE_RETROREFLECTION_WETNESS_eeda3dd7
    Code { len: 29248, fnv: 0x2eaf53b66d4f1e52, every_host: true, from: 0x7210, to: 0x7240, words: &[0xD507_009D, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0F37_3605, 0x0F39_3805, 0x0F3B_3A05, 0xBF82_F7F5] },
    Code { len: 30400, fnv: 0x95310a9615813b95, every_host: true, from: 0x5734, to: 0x573c, words: &[0xBF82_07D6] }, // PS_NoDir_PBR_MATERIAL_EYE_UNDERWATER_d91a9f83
    Code { len: 30400, fnv: 0x95310a9615813b95, every_host: true, from: 0x7690, to: 0x76c0, words: &[0xD507_00A4, 0x0000_562A, 0x84A9_2A29, 0x8029_FF29, 0x0100_0000, 0xBF08_2928, 0x8529_F2FF, 0x3ECC_CCCD, 0x0F3D_3C29, 0x0F41_4029, 0x0F49_4829, 0xBF82_F81F] },
    Code { len: 26176, fnv: 0xb6df26d743cdb6cf, every_host: true, from: 0x4d94, to: 0x4d9c, words: &[0xBF82_061E] }, // PS_NoDir_PBR_MATERIAL_EYE_WETNESS_eeda3dd7
    Code { len: 26176, fnv: 0xb6df26d743cdb6cf, every_host: true, from: 0x6610, to: 0x6640, words: &[0xD507_0098, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0F2D_2C05, 0x0F2F_2E05, 0x0F31_3005, 0xBF82_F9D7] },
    Code { len: 30016, fnv: 0x6983c7b4602673e5, every_host: true, from: 0x4be8, to: 0x4bf0, words: &[0xBF82_0A49] }, // PS_NoDir_PBR_MATERIAL_GLINTS_42ad1e50
    Code { len: 30016, fnv: 0x6983c7b4602673e5, every_host: true, from: 0x7510, to: 0x7540, words: &[0xD507_0071, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED6_D611, 0x0EDA_DA11, 0x0EE2_E211, 0xBF82_F5AC] },
    Code { len: 30208, fnv: 0x0de14b48e4b22184, every_host: true, from: 0x4c98, to: 0x4ca0, words: &[0xBF82_0A4D] }, // PS_NoDir_PBR_MATERIAL_GLINTS_GLOBAL_GLINTS_27310b67
    Code { len: 30208, fnv: 0x0de14b48e4b22184, every_host: true, from: 0x75d0, to: 0x7600, words: &[0xD507_0071, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED6_D611, 0x0EDA_DA11, 0x0EE2_E211, 0xBF82_F5A8] },
    Code { len: 34624, fnv: 0x46133c998857a85b, every_host: true, from: 0x5718, to: 0x5720, words: &[0xBF82_0BFD] }, // PS_NoDir_PBR_MATERIAL_GLINTS_UNDERWATER_d91a9f83
    Code { len: 34624, fnv: 0x46133c998857a85b, every_host: true, from: 0x8710, to: 0x8740, words: &[0xD507_0078, 0x0000_4E26, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0EE4_E425, 0x0EEE_EE25, 0x0EF0_F025, 0xBF82_F3F8] },
    Code { len: 30272, fnv: 0x5ccb886fb3403b6d, every_host: true, from: 0x4cc8, to: 0x4cd0, words: &[0xBF82_0A51] }, // PS_NoDir_PBR_MATERIAL_GLINTS_WETNESS_eeda3dd7
    Code { len: 30272, fnv: 0x5ccb886fb3403b6d, every_host: true, from: 0x7610, to: 0x7640, words: &[0xD507_005C, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EB4_B411, 0x0EB6_B611, 0x0EB8_B811, 0xBF82_F5A4] },
    Code { len: 18304, fnv: 0x9250fca21b9594d4, every_host: true, from: 0x3b00, to: 0x3b08, words: &[0xBF82_0313] }, // PS_NoDir_PBR_MATERIAL_HAIR_42ad1e50
    Code { len: 18304, fnv: 0x9250fca21b9594d4, every_host: true, from: 0x4750, to: 0x4780, words: &[0xD507_0078, 0x0000_2610, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EF0_F011, 0x0EEE_EE11, 0x0ED4_D411, 0xBF82_FCE2] },
    Code { len: 20096, fnv: 0x5047632c1d60149c, every_host: true, from: 0x40a0, to: 0x40a8, words: &[0xBF82_036B] }, // PS_NoDir_PBR_MATERIAL_HAIR_GLOBAL_GLINTS_27310b67
    Code { len: 20096, fnv: 0x5047632c1d60149c, every_host: true, from: 0x4e50, to: 0x4e80, words: &[0xD507_0078, 0x0000_2610, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EF0_F011, 0x0EE8_E811, 0x0ED0_D011, 0xBF82_FC8A] },
    Code { len: 22912, fnv: 0xd7d16189efb9ae2d, every_host: true, from: 0x4628, to: 0x4630, words: &[0xBF82_04C9] }, // PS_NoDir_PBR_MATERIAL_HAIR_UNDERWATER_d91a9f83
    Code { len: 22912, fnv: 0xd7d16189efb9ae2d, every_host: true, from: 0x5950, to: 0x5980, words: &[0xD507_007D, 0x0000_4E24, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0EFA_FA25, 0x0EF8_F825, 0x0EF6_F625, 0xBF82_FB2C] },
    Code { len: 20160, fnv: 0xab0bc80f7932b6a0, every_host: true, from: 0x40e0, to: 0x40e8, words: &[0xBF82_036B] }, // PS_NoDir_PBR_MATERIAL_HAIR_WETNESS_eeda3dd7
    Code { len: 20160, fnv: 0xab0bc80f7932b6a0, every_host: true, from: 0x4e90, to: 0x4ec0, words: &[0xD507_0080, 0x0000_2610, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0F01_0011, 0x0F05_0411, 0x0F07_0611, 0xBF82_FC8A] },
    Code { len: 18688, fnv: 0xa5e2f621ae47113a, every_host: true, from: 0x3550, to: 0x3558, words: &[0xBF82_04DF] }, // PS_NoDir_PBR_MATERIAL_HAZE_42ad1e50
    Code { len: 18688, fnv: 0xa5e2f621ae47113a, every_host: true, from: 0x48d0, to: 0x4900, words: &[0xD507_0059, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EAE_AE11, 0x0EB0_B011, 0x0EB2_B211, 0xBF82_FB16] },
    Code { len: 21568, fnv: 0xbc50579a7371ffb0, every_host: true, from: 0x3d88, to: 0x3d90, words: &[0xBF82_05A1] }, // PS_NoDir_PBR_MATERIAL_HAZE_GLOBAL_GLINTS_27310b67
    Code { len: 21568, fnv: 0xbc50579a7371ffb0, every_host: true, from: 0x5410, to: 0x5440, words: &[0xD507_006A, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EC8_C811, 0x0ED2_D211, 0x0ED4_D411, 0xBF82_FA54] },
    Code { len: 23296, fnv: 0xb09bb81a60b553d0, every_host: true, from: 0x4040, to: 0x4048, words: &[0xBF82_06A3] }, // PS_NoDir_PBR_MATERIAL_HAZE_UNDERWATER_d91a9f83
    Code { len: 23296, fnv: 0xb09bb81a60b553d0, every_host: true, from: 0x5ad0, to: 0x5b00, words: &[0xD507_0063, 0x0000_4E26, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0EC0_C025, 0x0EC4_C425, 0x0EC6_C625, 0xBF82_F952] },
    Code { len: 21696, fnv: 0x1a2842f6994092e1, every_host: true, from: 0x3de0, to: 0x3de8, words: &[0xBF82_05AB] }, // PS_NoDir_PBR_MATERIAL_HAZE_WETNESS_eeda3dd7
    Code { len: 21696, fnv: 0x1a2842f6994092e1, every_host: true, from: 0x5490, to: 0x54c0, words: &[0xD507_0064, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EC4_C411, 0x0EC6_C611, 0x0EC8_C811, 0xBF82_FA4A] },
    Code { len: 19456, fnv: 0xd99064fc650eb70f, every_host: true, from: 0x39d8, to: 0x39e0, words: &[0xBF82_047D] }, // PS_NoDir_PBR_MATERIAL_IRIDESCENCE_42ad1e50
    Code { len: 19456, fnv: 0xd99064fc650eb70f, every_host: true, from: 0x4bd0, to: 0x4c00, words: &[0xD507_0066, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EC0_C011, 0x0ECA_CA11, 0x0ECC_CC11, 0xBF82_FB78] },
    Code { len: 31424, fnv: 0xfe8e32eeb35e3a89, every_host: true, from: 0x51bc, to: 0x51c4, words: &[0xBF82_0A34] }, // PS_NoDir_PBR_MATERIAL_IRIDESCENCE_GLOBAL_GLINTS_27310b67
    Code { len: 31424, fnv: 0xfe8e32eeb35e3a89, every_host: true, from: 0x7a90, to: 0x7ac0, words: &[0xD507_0076, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EF0_F011, 0x0EEE_EE11, 0x0EEC_EC11, 0xBF82_F5C1] },
    Code { len: 24064, fnv: 0x54c6f0d8e4e8fd3c, every_host: true, from: 0x4504, to: 0x450c, words: &[0xBF82_0632] }, // PS_NoDir_PBR_MATERIAL_IRIDESCENCE_UNDERWATER_d91a9f83
    Code { len: 24064, fnv: 0x54c6f0d8e4e8fd3c, every_host: true, from: 0x5dd0, to: 0x5e00, words: &[0xD507_006A, 0x0000_5E2E, 0x84AD_2E2D, 0x802D_FF2D, 0x0100_0000, 0xBF08_2D2C, 0x852D_F2FF, 0x3ECC_CCCD, 0x0ECE_CE2D, 0x0ED2_D22D, 0x0ED4_D42D, 0xBF82_F9C3] },
    Code { len: 23552, fnv: 0xbd08996b1d93dfc1, every_host: true, from: 0x4290, to: 0x4298, words: &[0xBF82_064F] }, // PS_NoDir_PBR_MATERIAL_IRIDESCENCE_WETNESS_eeda3dd7
    Code { len: 23552, fnv: 0xbd08996b1d93dfc1, every_host: true, from: 0x5bd0, to: 0x5c00, words: &[0xD507_0078, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EE4_E411, 0x0EEE_EE11, 0x0EF0_F011, 0xBF82_F9A6] },
    Code { len: 20864, fnv: 0x3de9b1ef760615ea, every_host: true, from: 0x3a38, to: 0x3a40, words: &[0xBF82_05C5] }, // PS_NoDir_PBR_MATERIAL_RADIAL_DIFFRACTION_42ad1e50
    Code { len: 20864, fnv: 0x3de9b1ef760615ea, every_host: true, from: 0x5150, to: 0x5180, words: &[0xD507_0069, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ECC_CC11, 0x0ED0_D011, 0x0ED2_D211, 0xBF82_FA30] },
    Code { len: 31552, fnv: 0xd27c1ced50827ce4, every_host: true, from: 0x51a4, to: 0x51ac, words: &[0xBF82_0A5A] }, // PS_NoDir_PBR_MATERIAL_RADIAL_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 31552, fnv: 0xd27c1ced50827ce4, every_host: true, from: 0x7b10, to: 0x7b40, words: &[0xD507_0066, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EC8_C811, 0x0ECA_CA11, 0x0ECC_CC11, 0xBF82_F59B] },
    Code { len: 25152, fnv: 0x1fc4c41e353d18d6, every_host: true, from: 0x44a4, to: 0x44ac, words: &[0xBF82_075A] }, // PS_NoDir_PBR_MATERIAL_RADIAL_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 25152, fnv: 0x1fc4c41e353d18d6, every_host: true, from: 0x6210, to: 0x6240, words: &[0xD507_006B, 0x0000_5E2E, 0x84AD_2E2D, 0x802D_FF2D, 0x0100_0000, 0xBF08_2D2C, 0x852D_F2FF, 0x3ECC_CCCD, 0x0ECC_CC2D, 0x0ED4_D42D, 0x0ED6_D62D, 0xBF82_F89B] },
    Code { len: 23872, fnv: 0x597bdfc7afd64943, every_host: true, from: 0x42f0, to: 0x42f8, words: &[0xBF82_0687] }, // PS_NoDir_PBR_MATERIAL_RADIAL_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 23872, fnv: 0x597bdfc7afd64943, every_host: true, from: 0x5d10, to: 0x5d40, words: &[0xD507_007B, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EEA_EA11, 0x0EF4_F411, 0x0EF6_F611, 0xBF82_F96E] },
    Code { len: 19136, fnv: 0x2596e9cd35933d04, every_host: true, from: 0x3940, to: 0x3948, words: &[0xBF82_0453] }, // PS_NoDir_PBR_MATERIAL_RETROREFLECTION_42ad1e50
    Code { len: 19136, fnv: 0x2596e9cd35933d04, every_host: true, from: 0x4a90, to: 0x4ac0, words: &[0xD507_0067, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EC2_C211, 0x0EC6_C611, 0x0ECE_CE11, 0xBF82_FBA2] },
    Code { len: 22144, fnv: 0x47552cdb61b9ab79, every_host: true, from: 0x3a90, to: 0x3a98, words: &[0xBF82_06EF] }, // PS_NoDir_PBR_MATERIAL_RETROREFLECTION_DIFFRACTION_42ad1e50
    Code { len: 22144, fnv: 0x47552cdb61b9ab79, every_host: true, from: 0x5650, to: 0x5680, words: &[0xD507_006C, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ECC_CC11, 0x0ED0_D011, 0x0ED8_D811, 0xBF82_F906] },
    Code { len: 32192, fnv: 0x1162269ec841ef67, every_host: true, from: 0x51a0, to: 0x51a8, words: &[0xBF82_0AFB] }, // PS_NoDir_PBR_MATERIAL_RETROREFLECTION_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 32192, fnv: 0x1162269ec841ef67, every_host: true, from: 0x7d90, to: 0x7dc0, words: &[0xD507_006E, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ECE_CE11, 0x0ED6_D611, 0x0EDC_DC11, 0xBF82_F4FA] },
    Code { len: 26368, fnv: 0xde637d4e4663fc81, every_host: true, from: 0x44b8, to: 0x44c0, words: &[0xBF82_0885] }, // PS_NoDir_PBR_MATERIAL_RETROREFLECTION_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 26368, fnv: 0xde637d4e4663fc81, every_host: true, from: 0x66d0, to: 0x6700, words: &[0xD507_006B, 0x0000_4E26, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0ED2_D225, 0x0ED4_D425, 0x0ED6_D625, 0xBF82_F770] },
    Code { len: 25280, fnv: 0x8d2ddedeab2a5c55, every_host: true, from: 0x435c, to: 0x4364, words: &[0xBF82_07CC] }, // PS_NoDir_PBR_MATERIAL_RETROREFLECTION_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 25280, fnv: 0x8d2ddedeab2a5c55, every_host: true, from: 0x6290, to: 0x62c0, words: &[0xD507_0073, 0x0000_2611, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ECC_CC11, 0x0EE6_E611, 0x0EE2_E211, 0xBF82_F829] },
    Code { len: 29440, fnv: 0x3d5423be2b0d6345, every_host: true, from: 0x5130, to: 0x5138, words: &[0xBF82_0867] }, // PS_NoDir_PBR_MATERIAL_RETROREFLECTION_GLOBAL_GLINTS_27310b67
    Code { len: 29440, fnv: 0x3d5423be2b0d6345, every_host: true, from: 0x72d0, to: 0x7300, words: &[0xD507_0074, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED0_D011, 0x0EE2_E211, 0x0EE8_E811, 0xBF82_F78E] },
    Code { len: 23616, fnv: 0xdb3c896eef615443, every_host: true, from: 0x4440, to: 0x4448, words: &[0xBF82_05F3] }, // PS_NoDir_PBR_MATERIAL_RETROREFLECTION_UNDERWATER_d91a9f83
    Code { len: 23616, fnv: 0xdb3c896eef615443, every_host: true, from: 0x5c10, to: 0x5c40, words: &[0xD507_0066, 0x0000_4E26, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0EC8_C825, 0x0ECA_CA25, 0x0ECC_CC25, 0xBF82_FA02] },
    Code { len: 22272, fnv: 0x1cbe1e18f5a0fcda, every_host: true, from: 0x4240, to: 0x4248, words: &[0xBF82_0523] }, // PS_NoDir_PBR_MATERIAL_RETROREFLECTION_WETNESS_eeda3dd7
    Code { len: 22272, fnv: 0x1cbe1e18f5a0fcda, every_host: true, from: 0x56d0, to: 0x5700, words: &[0xD507_0076, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EE6_E611, 0x0EEA_EA11, 0x0EEC_EC11, 0xBF82_FAD2] },
    Code { len: 20096, fnv: 0x963ff6595ae43b1b, every_host: true, from: 0x3d58, to: 0x3d60, words: &[0xBF82_043D] }, // PS_NoDir_PBR_MATERIAL_SHEEN_42ad1e50
    Code { len: 20096, fnv: 0x963ff6595ae43b1b, every_host: true, from: 0x4e50, to: 0x4e80, words: &[0xD507_006D, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED6_D611, 0x0ED8_D811, 0x0EDA_DA11, 0xBF82_FBB8] },
    Code { len: 21440, fnv: 0xf3949ba127773d57, every_host: true, from: 0x41f4, to: 0x41fc, words: &[0xBF82_0466] }, // PS_NoDir_PBR_MATERIAL_SHEEN_ANISOTROPY_42ad1e50
    Code { len: 21440, fnv: 0xf3949ba127773d57, every_host: true, from: 0x5390, to: 0x53c0, words: &[0xD507_0073, 0x0000_2611, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EDC_DC11, 0x0EE6_E611, 0x0EE4_E411, 0xBF82_FB8F] },
    Code { len: 32320, fnv: 0xda42da462276f12d, every_host: true, from: 0x59bc, to: 0x59c4, words: &[0xBF82_0914] }, // PS_NoDir_PBR_MATERIAL_SHEEN_ANISOTROPY_GLOBAL_GLINTS_27310b67
    Code { len: 32320, fnv: 0xda42da462276f12d, every_host: true, from: 0x7e10, to: 0x7e40, words: &[0xD507_0091, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0F27_2611, 0x0F25_2411, 0x0F23_2211, 0xBF82_F6E1] },
    Code { len: 21824, fnv: 0x485f490bd45102f7, every_host: true, from: 0x4338, to: 0x4340, words: &[0xBF82_0475] }, // PS_NoDir_PBR_MATERIAL_SHEEN_ANISOTROPY_SSS_42ad1e50
    Code { len: 21824, fnv: 0x485f490bd45102f7, every_host: true, from: 0x5510, to: 0x5540, words: &[0xD507_0083, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EFA_FA11, 0x0F05_0411, 0x0F07_0611, 0xBF82_FB80] },
    Code { len: 33088, fnv: 0x743bb907351f0918, every_host: true, from: 0x5c44, to: 0x5c4c, words: &[0xBF82_0932] }, // PS_NoDir_PBR_MATERIAL_SHEEN_ANISOTROPY_SSS_GLOBAL_GLINTS_27310b67
    Code { len: 33088, fnv: 0x743bb907351f0918, every_host: true, from: 0x8110, to: 0x8140, words: &[0xD507_0097, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0F35_3411, 0x0F33_3211, 0x0F2F_2E11, 0xBF82_F6C3] },
    Code { len: 26304, fnv: 0xe85932623b09112b, every_host: true, from: 0x4e2c, to: 0x4e34, words: &[0xBF82_0618] }, // PS_NoDir_PBR_MATERIAL_SHEEN_ANISOTROPY_SSS_UNDERWATER_d91a9f83
    Code { len: 26304, fnv: 0xe85932623b09112b, every_host: true, from: 0x6690, to: 0x66c0, words: &[0xD507_0089, 0x0000_5E2E, 0x84AD_2E2D, 0x802D_FF2D, 0x0100_0000, 0xBF08_2D2C, 0x852D_F2FF, 0x3ECC_CCCD, 0x0F0D_0C2D, 0x0F11_102D, 0x0F13_122D, 0xBF82_F9DD] },
    Code { len: 24832, fnv: 0x8a5c6a05851b9ef3, every_host: true, from: 0x4bb0, to: 0x4bb8, words: &[0xBF82_0547] }, // PS_NoDir_PBR_MATERIAL_SHEEN_ANISOTROPY_SSS_WETNESS_eeda3dd7
    Code { len: 24832, fnv: 0x8a5c6a05851b9ef3, every_host: true, from: 0x60d0, to: 0x6100, words: &[0xD507_0096, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0F21_2011, 0x0F2B_2A11, 0x0F2D_2C11, 0xBF82_FAAE] },
    Code { len: 25664, fnv: 0x6b1d87240d755a16, every_host: true, from: 0x4be4, to: 0x4bec, words: &[0xBF82_060A] }, // PS_NoDir_PBR_MATERIAL_SHEEN_ANISOTROPY_UNDERWATER_d91a9f83
    Code { len: 25664, fnv: 0x6b1d87240d755a16, every_host: true, from: 0x6410, to: 0x6440, words: &[0xD507_0082, 0x0000_5E2E, 0x84AD_2E2D, 0x802D_FF2D, 0x0100_0000, 0xBF08_2D2C, 0x852D_F2FF, 0x3ECC_CCCD, 0x0EFE_FE2D, 0x0F03_022D, 0x0F05_042D, 0xBF82_F9EB] },
    Code { len: 24576, fnv: 0xd756d4f0768a2197, every_host: true, from: 0x4ac4, to: 0x4acc, words: &[0xBF82_0542] }, // PS_NoDir_PBR_MATERIAL_SHEEN_ANISOTROPY_WETNESS_eeda3dd7
    Code { len: 24576, fnv: 0xd756d4f0768a2197, every_host: true, from: 0x5fd0, to: 0x6000, words: &[0xD507_0085, 0x0000_2611, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EFE_FE11, 0x0F0B_0A11, 0x0F01_0011, 0xBF82_FAB3] },
    Code { len: 31040, fnv: 0xdd3e3ccd230122ab, every_host: true, from: 0x553c, to: 0x5544, words: &[0xBF82_08F4] }, // PS_NoDir_PBR_MATERIAL_SHEEN_GLOBAL_GLINTS_27310b67
    Code { len: 31040, fnv: 0xdd3e3ccd230122ab, every_host: true, from: 0x7910, to: 0x7940, words: &[0xD507_0079, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED0_D011, 0x0ED6_D611, 0x0EF2_F211, 0xBF82_F701] },
    Code { len: 21248, fnv: 0xe4d818095dc67b7d, every_host: true, from: 0x3db8, to: 0x3dc0, words: &[0xBF82_0545] }, // PS_NoDir_PBR_MATERIAL_SHEEN_IRIDESCENCE_42ad1e50
    Code { len: 21248, fnv: 0xe4d818095dc67b7d, every_host: true, from: 0x52d0, to: 0x5300, words: &[0xD507_006D, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ECE_CE11, 0x0ED8_D811, 0x0EDA_DA11, 0xBF82_FAB0] },
    Code { len: 32256, fnv: 0x70da9d6c4338ccf7, every_host: true, from: 0x55d4, to: 0x55dc, words: &[0xBF82_09FE] }, // PS_NoDir_PBR_MATERIAL_SHEEN_IRIDESCENCE_GLOBAL_GLINTS_27310b67
    Code { len: 32256, fnv: 0x70da9d6c4338ccf7, every_host: true, from: 0x7dd0, to: 0x7e00, words: &[0xD507_007C, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED0_D011, 0x0ED4_D411, 0x0EF8_F811, 0xBF82_F5F7] },
    Code { len: 25664, fnv: 0xb220a87b43254719, every_host: true, from: 0x4804, to: 0x480c, words: &[0xBF82_0702] }, // PS_NoDir_PBR_MATERIAL_SHEEN_IRIDESCENCE_UNDERWATER_d91a9f83
    Code { len: 25664, fnv: 0xb220a87b43254719, every_host: true, from: 0x6410, to: 0x6440, words: &[0xD507_006E, 0x0000_5E2E, 0x84AD_2E2D, 0x802D_FF2D, 0x0100_0000, 0xBF08_2D2C, 0x852D_F2FF, 0x3ECC_CCCD, 0x0ED2_D22D, 0x0EDA_DA2D, 0x0EDC_DC2D, 0xBF82_F8F3] },
    Code { len: 24320, fnv: 0xded5d6412c14de21, every_host: true, from: 0x4650, to: 0x4658, words: &[0xBF82_061F] }, // PS_NoDir_PBR_MATERIAL_SHEEN_IRIDESCENCE_WETNESS_eeda3dd7
    Code { len: 24320, fnv: 0xded5d6412c14de21, every_host: true, from: 0x5ed0, to: 0x5f00, words: &[0xD507_007F, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EEC_EC11, 0x0EFC_FC11, 0x0EFE_FE11, 0xBF82_F9D6] },
    Code { len: 24448, fnv: 0x3053d862dab6d881, every_host: true, from: 0x478c, to: 0x4794, words: &[0xBF82_05F0] }, // PS_NoDir_PBR_MATERIAL_SHEEN_UNDERWATER_d91a9f83
    Code { len: 24448, fnv: 0x3053d862dab6d881, every_host: true, from: 0x5f50, to: 0x5f80, words: &[0xD507_006F, 0x0000_5E2E, 0x84AD_2E2D, 0x802D_FF2D, 0x0100_0000, 0xBF08_2D2C, 0x852D_F2FF, 0x3ECC_CCCD, 0x0ED4_D42D, 0x0EDC_DC2D, 0x0EDE_DE2D, 0xBF82_FA05] },
    Code { len: 23360, fnv: 0x1e51aabb587fbc53, every_host: true, from: 0x4644, to: 0x464c, words: &[0xBF82_0532] }, // PS_NoDir_PBR_MATERIAL_SHEEN_WETNESS_eeda3dd7
    Code { len: 23360, fnv: 0x1e51aabb587fbc53, every_host: true, from: 0x5b10, to: 0x5b40, words: &[0xD507_0074, 0x0000_2611, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EDC_DC11, 0x0EE8_E811, 0x0EDE_DE11, 0xBF82_FAC3] },
    Code { len: 21376, fnv: 0xa9b365a742685fee, every_host: true, from: 0x4378, to: 0x4380, words: &[0xBF82_03F5] }, // PS_NoDir_PBR_MATERIAL_SKIN_42ad1e50
    Code { len: 21376, fnv: 0xa9b365a742685fee, every_host: true, from: 0x5350, to: 0x5380, words: &[0xD507_0077, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED6_D611, 0x0EEC_EC11, 0x0EEE_EE11, 0xBF82_FC00] },
    Code { len: 24256, fnv: 0x487b9ef6405fd61d, every_host: true, from: 0x4b40, to: 0x4b48, words: &[0xBF82_04D3] }, // PS_NoDir_PBR_MATERIAL_SKIN_GLOBAL_GLINTS_27310b67
    Code { len: 24256, fnv: 0x487b9ef6405fd61d, every_host: true, from: 0x5e90, to: 0x5ec0, words: &[0xD507_0086, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0F01_0011, 0x0F0B_0A11, 0x0F0D_0C11, 0xBF82_FB22] },
    Code { len: 25920, fnv: 0xad7b2ddd32a34960, every_host: true, from: 0x4e78, to: 0x4e80, words: &[0xBF82_05A5] }, // PS_NoDir_PBR_MATERIAL_SKIN_UNDERWATER_d91a9f83
    Code { len: 25920, fnv: 0xad7b2ddd32a34960, every_host: true, from: 0x6510, to: 0x6540, words: &[0xD507_0077, 0x0000_562A, 0x84A9_2A29, 0x8029_FF29, 0x0100_0000, 0xBF08_2928, 0x8529_F2FF, 0x3ECC_CCCD, 0x0EEA_EA29, 0x0EEC_EC29, 0x0EEE_EE29, 0xBF82_FA50] },
    Code { len: 24448, fnv: 0x382b6a2417634b33, every_host: true, from: 0x4c0c, to: 0x4c14, words: &[0xBF82_04D0] }, // PS_NoDir_PBR_MATERIAL_SKIN_WETNESS_eeda3dd7
    Code { len: 24448, fnv: 0x382b6a2417634b33, every_host: true, from: 0x5f50, to: 0x5f80, words: &[0xD507_0087, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0F09_0805, 0x0F0D_0C05, 0x0F0F_0E05, 0xBF82_FB25] },
    Code { len: 17024, fnv: 0xeeef36bbfdc2be68, every_host: true, from: 0x34f8, to: 0x3500, words: &[0xBF82_0355] }, // PS_NoDir_PBR_MATERIAL_STANDARD_42ad1e50
    Code { len: 17024, fnv: 0xeeef36bbfdc2be68, every_host: true, from: 0x4250, to: 0x4280, words: &[0xD507_005A, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EA8_A811, 0x0EAC_AC11, 0x0EB4_B411, 0xBF82_FCA0] },
    Code { len: 27392, fnv: 0x9eee9588a8a3fa70, every_host: true, from: 0x4d28, to: 0x4d30, words: &[0xBF82_0769] }, // PS_NoDir_PBR_MATERIAL_STANDARD_GLOBAL_GLINTS_27310b67
    Code { len: 27392, fnv: 0x9eee9588a8a3fa70, every_host: true, from: 0x6ad0, to: 0x6b00, words: &[0xD507_0074, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED6_D611, 0x0EE6_E611, 0x0EE8_E811, 0xBF82_F88C] },
    Code { len: 21440, fnv: 0x9647c0449d4f274a, every_host: true, from: 0x3fa0, to: 0x3fa8, words: &[0xBF82_04FB] }, // PS_NoDir_PBR_MATERIAL_STANDARD_UNDERWATER_d91a9f83
    Code { len: 21440, fnv: 0x9647c0449d4f274a, every_host: true, from: 0x5390, to: 0x53c0, words: &[0xD507_005D, 0x0000_4E26, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0EB0_B025, 0x0EB2_B225, 0x0EBA_BA25, 0xBF82_FAFA] },
    Code { len: 20224, fnv: 0xfa23eef901709f9f, every_host: true, from: 0x3e10, to: 0x3e18, words: &[0xBF82_042F] }, // PS_NoDir_PBR_MATERIAL_STANDARD_WETNESS_eeda3dd7
    Code { len: 20224, fnv: 0xfa23eef901709f9f, every_host: true, from: 0x4ed0, to: 0x4f00, words: &[0xD507_006D, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED0_D011, 0x0ED8_D811, 0x0EDA_DA11, 0xBF82_FBC6] },
    Code { len: 30848, fnv: 0xd5925f5370c9eea5, every_host: true, from: 0x4e24, to: 0x4e2c, words: &[0xBF82_0A8A] }, // PS_NoDir_PBR_MATERIAL_TERRAIN_GLINTS_42ad1e50
    Code { len: 30848, fnv: 0xd5925f5370c9eea5, every_host: true, from: 0x7850, to: 0x7880, words: &[0xD507_006C, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EDC_DC11, 0x0EDA_DA11, 0x0ED8_D811, 0xBF82_F56B] },
    Code { len: 31040, fnv: 0x68d105468c99b13d, every_host: true, from: 0x4ec4, to: 0x4ecc, words: &[0xBF82_0A92] }, // PS_NoDir_PBR_MATERIAL_TERRAIN_GLINTS_GLOBAL_GLINTS_27310b67
    Code { len: 31040, fnv: 0x68d105468c99b13d, every_host: true, from: 0x7910, to: 0x7940, words: &[0xD507_006C, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EDC_DC11, 0x0EDA_DA11, 0x0ED8_D811, 0xBF82_F563] },
    Code { len: 32000, fnv: 0x0df0ce1e646048ec, every_host: true, from: 0x51d4, to: 0x51dc, words: &[0xBF82_0ABE] }, // PS_NoDir_PBR_MATERIAL_TERRAIN_GLINTS_TRANSLUCENCY_42ad1e50
    Code { len: 32000, fnv: 0x0df0ce1e646048ec, every_host: true, from: 0x7cd0, to: 0x7d00, words: &[0xD507_006B, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EB4_B411, 0x0EB6_B611, 0x0ED6_D611, 0xBF82_F537] },
    Code { len: 32128, fnv: 0x709f2db6c5c4b82d, every_host: true, from: 0x525c, to: 0x5264, words: &[0xBF82_0ABC] }, // PS_NoDir_PBR_MATERIAL_TERRAIN_GLINTS_TRANSLUCENCY_GLOBAL_GLINTS_27310b67
    Code { len: 32128, fnv: 0x709f2db6c5c4b82d, every_host: true, from: 0x7d50, to: 0x7d80, words: &[0xD507_006B, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EB4_B411, 0x0EB6_B611, 0x0ED6_D611, 0xBF82_F539] },
    Code { len: 36608, fnv: 0xff25bfbc43fcacf4, every_host: true, from: 0x5cc4, to: 0x5ccc, words: &[0xBF82_0C82] }, // PS_NoDir_PBR_MATERIAL_TERRAIN_GLINTS_TRANSLUCENCY_UNDERWATER_d91a9f83
    Code { len: 36608, fnv: 0xff25bfbc43fcacf4, every_host: true, from: 0x8ed0, to: 0x8f00, words: &[0xD507_0074, 0x0000_4E26, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0EFC_FC25, 0x0EFA_FA25, 0x0EE8_E825, 0xBF82_F373] },
    Code { len: 32448, fnv: 0x37b2ef8c68d4266c, every_host: true, from: 0x5374, to: 0x537c, words: &[0xBF82_0AC6] }, // PS_NoDir_PBR_MATERIAL_TERRAIN_GLINTS_TRANSLUCENCY_WETNESS_eeda3dd7
    Code { len: 32448, fnv: 0x37b2ef8c68d4266c, every_host: true, from: 0x7e90, to: 0x7ec0, words: &[0xD507_0076, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EF4_F411, 0x0EF2_F211, 0x0EEC_EC11, 0xBF82_F52F] },
    Code { len: 35264, fnv: 0xc358c1152720b333, every_host: true, from: 0x58a4, to: 0x58ac, words: &[0xBF82_0C3A] }, // PS_NoDir_PBR_MATERIAL_TERRAIN_GLINTS_UNDERWATER_d91a9f83
    Code { len: 35264, fnv: 0xc358c1152720b333, every_host: true, from: 0x8990, to: 0x89c0, words: &[0xD507_005C, 0x0000_4E26, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0EB4_B425, 0x0EB6_B625, 0x0EB8_B825, 0xBF82_F3BB] },
    Code { len: 31168, fnv: 0x3ec3550f3016dbba, every_host: true, from: 0x4f2c, to: 0x4f34, words: &[0xBF82_0A98] }, // PS_NoDir_PBR_MATERIAL_TERRAIN_GLINTS_WETNESS_eeda3dd7
    Code { len: 31168, fnv: 0x3ec3550f3016dbba, every_host: true, from: 0x7990, to: 0x79c0, words: &[0xD507_005D, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EB8_B811, 0x0EBC_BC11, 0x0EBA_BA11, 0xBF82_F55D] },
    Code { len: 18176, fnv: 0x8bc04b47744a88c5, every_host: true, from: 0x3898, to: 0x38a0, words: &[0xBF82_038D] }, // PS_NoDir_PBR_MATERIAL_TRANSLUCENCY_42ad1e50
    Code { len: 18176, fnv: 0x8bc04b47744a88c5, every_host: true, from: 0x46d0, to: 0x4700, words: &[0xD507_005F, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EB8_B811, 0x0EBC_BC11, 0x0EBE_BE11, 0xBF82_FC68] },
    Code { len: 28480, fnv: 0x780fe5e80f541d9e, every_host: true, from: 0x50a8, to: 0x50b0, words: &[0xBF82_0799] }, // PS_NoDir_PBR_MATERIAL_TRANSLUCENCY_GLOBAL_GLINTS_27310b67
    Code { len: 28480, fnv: 0x780fe5e80f541d9e, every_host: true, from: 0x6f10, to: 0x6f40, words: &[0xD507_006F, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EB4_B411, 0x0EC6_C611, 0x0EDE_DE11, 0xBF82_F85C] },
    Code { len: 22656, fnv: 0x1d45b32930c89021, every_host: true, from: 0x4370, to: 0x4378, words: &[0xBF82_0537] }, // PS_NoDir_PBR_MATERIAL_TRANSLUCENCY_UNDERWATER_d91a9f83
    Code { len: 22656, fnv: 0x1d45b32930c89021, every_host: true, from: 0x5850, to: 0x5880, words: &[0xD507_0068, 0x0000_562A, 0x84A9_2A29, 0x8029_FF29, 0x0100_0000, 0xBF08_2928, 0x8529_F2FF, 0x3ECC_CCCD, 0x0EC4_C429, 0x0ECE_CE29, 0x0ED0_D029, 0xBF82_FABE] },
    Code { len: 21312, fnv: 0xe7a356a3b9a3dfae, every_host: true, from: 0x4180, to: 0x4188, words: &[0xBF82_0463] }, // PS_NoDir_PBR_MATERIAL_TRANSLUCENCY_WETNESS_eeda3dd7
    Code { len: 21312, fnv: 0xe7a356a3b9a3dfae, every_host: true, from: 0x5310, to: 0x5340, words: &[0xD507_0071, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EDC_DC11, 0x0EE0_E011, 0x0EE2_E211, 0xBF82_FB92] },
    Code { len: 22656, fnv: 0xb189702082e0aa55, every_host: true, from: 0x49f0, to: 0x49f8, words: &[0xBF82_0397] }, // PS_PBR_MATERIAL_ANISOTROPY_42ad1e50
    Code { len: 22656, fnv: 0xb189702082e0aa55, every_host: true, from: 0x5850, to: 0x5880, words: &[0xD507_0072, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED8_D811, 0x0EE2_E211, 0x0EE4_E411, 0xBF82_FC5E] },
    Code { len: 37824, fnv: 0x71a24a953f6032ec, every_host: true, from: 0x720c, to: 0x7214, words: &[0xBF82_0860] }, // PS_PBR_MATERIAL_ANISOTROPY_GLOBAL_GLINTS_27310b67
    Code { len: 37824, fnv: 0x71a24a953f6032ec, every_host: true, from: 0x9390, to: 0x93c0, words: &[0xD507_0075, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EDC_DC11, 0x0EE8_E811, 0x0EEA_EA11, 0xBF82_F795] },
    Code { len: 29056, fnv: 0xa7bea7d10180d1a4, every_host: true, from: 0x5c1c, to: 0x5c24, words: &[0xBF82_054C] }, // PS_PBR_MATERIAL_ANISOTROPY_UNDERWATER_d91a9f83
    Code { len: 29056, fnv: 0xa7bea7d10180d1a4, every_host: true, from: 0x7150, to: 0x7180, words: &[0xD507_0078, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EEA_EA05, 0x0EEE_EE05, 0x0EF0_F005, 0xBF82_FAA9] },
    Code { len: 26240, fnv: 0x6f04ff825a4781fd, every_host: true, from: 0x5494, to: 0x549c, words: &[0xBF82_046E] }, // PS_PBR_MATERIAL_ANISOTROPY_WETNESS_eeda3dd7
    Code { len: 26240, fnv: 0x6f04ff825a4781fd, every_host: true, from: 0x6650, to: 0x6680, words: &[0xD507_0085, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EFE_FE05, 0x0F09_0805, 0x0F0B_0A05, 0xBF82_FB87] },
    Code { len: 24448, fnv: 0xe2057a02d5c413f1, every_host: true, from: 0x4758, to: 0x4760, words: &[0xBF82_05FD] }, // PS_PBR_MATERIAL_BLURTRANSMISSION_42ad1e50
    Code { len: 24448, fnv: 0xe2057a02d5c413f1, every_host: true, from: 0x5f50, to: 0x5f80, words: &[0xD507_0069, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ECC_CC11, 0x0ED0_D011, 0x0ED2_D211, 0xBF82_F9F8] },
    Code { len: 39488, fnv: 0xd6d169c6b5f10c52, every_host: true, from: 0x6f6c, to: 0x6f74, words: &[0xBF82_0AA8] }, // PS_PBR_MATERIAL_BLURTRANSMISSION_GLOBAL_GLINTS_27310b67
    Code { len: 39488, fnv: 0xd6d169c6b5f10c52, every_host: true, from: 0x9a10, to: 0x9a40, words: &[0xD507_007A, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EF8_F811, 0x0EF6_F611, 0x0EF4_F411, 0xBF82_F54D] },
    Code { len: 30592, fnv: 0xefd335540ce2bc73, every_host: true, from: 0x58a4, to: 0x58ac, words: &[0xBF82_07AA] }, // PS_PBR_MATERIAL_BLURTRANSMISSION_UNDERWATER_d91a9f83
    Code { len: 30592, fnv: 0xefd335540ce2bc73, every_host: true, from: 0x7750, to: 0x7780, words: &[0xD507_006B, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0ECC_CC05, 0x0ED4_D405, 0x0ED6_D605, 0xBF82_F84B] },
    Code { len: 27968, fnv: 0x456d2cf64c23458f, every_host: true, from: 0x51e4, to: 0x51ec, words: &[0xBF82_06CA] }, // PS_PBR_MATERIAL_BLURTRANSMISSION_WETNESS_eeda3dd7
    Code { len: 27968, fnv: 0x456d2cf64c23458f, every_host: true, from: 0x6d10, to: 0x6d40, words: &[0xD507_007B, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EEA_EA05, 0x0EF4_F405, 0x0EF6_F605, 0xBF82_F92B] },
    Code { len: 23360, fnv: 0xf62d50e6e29634de, every_host: true, from: 0x4ab8, to: 0x4ac0, words: &[0xBF82_0415] }, // PS_PBR_MATERIAL_CLEARCOAT_42ad1e50
    Code { len: 23360, fnv: 0xf62d50e6e29634de, every_host: true, from: 0x5b10, to: 0x5b40, words: &[0xD507_006E, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EC8_C811, 0x0EDA_DA11, 0x0EDC_DC11, 0xBF82_FBE0] },
    Code { len: 24128, fnv: 0x11568410e684bfa0, every_host: true, from: 0x4d48, to: 0x4d50, words: &[0xBF82_0431] }, // PS_PBR_MATERIAL_CLEARCOAT_ANISOTROPY_42ad1e50
    Code { len: 24128, fnv: 0x11568410e684bfa0, every_host: true, from: 0x5e10, to: 0x5e40, words: &[0xD507_007F, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EEE_EE11, 0x0EFC_FC11, 0x0EFE_FE11, 0xBF82_FBC4] },
    Code { len: 38336, fnv: 0x1da7f1bcd5302315, every_host: true, from: 0x74c8, to: 0x74d0, words: &[0xBF82_0831] }, // PS_PBR_MATERIAL_CLEARCOAT_ANISOTROPY_GLOBAL_GLINTS_27310b67
    Code { len: 38336, fnv: 0x1da7f1bcd5302315, every_host: true, from: 0x9590, to: 0x95c0, words: &[0xD507_009C, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0F33_3211, 0x0F37_3611, 0x0F39_3811, 0xBF82_F7C4] },
    Code { len: 30336, fnv: 0x190aa831b837a458, every_host: true, from: 0x5f10, to: 0x5f18, words: &[0xBF82_05CF] }, // PS_PBR_MATERIAL_CLEARCOAT_ANISOTROPY_UNDERWATER_d91a9f83
    Code { len: 30336, fnv: 0x190aa831b837a458, every_host: true, from: 0x7650, to: 0x7680, words: &[0xD507_0084, 0x0000_4E26, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0F03_0225, 0x0F07_0625, 0x0F09_0825, 0xBF82_FA26] },
    Code { len: 27712, fnv: 0x32784e232f7ca56c, every_host: true, from: 0x5814, to: 0x581c, words: &[0xBF82_04FE] }, // PS_PBR_MATERIAL_CLEARCOAT_ANISOTROPY_WETNESS_eeda3dd7
    Code { len: 27712, fnv: 0x32784e232f7ca56c, every_host: true, from: 0x6c10, to: 0x6c40, words: &[0xD507_0093, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0F15_1405, 0x0F25_2405, 0x0F27_2605, 0xBF82_FAF7] },
    Code { len: 31616, fnv: 0xb02cdbb7cfabcaf5, every_host: true, from: 0x5a30, to: 0x5a38, words: &[0xBF82_0847] }, // PS_PBR_MATERIAL_CLEARCOAT_DIFFRACTION_42ad1e50
    Code { len: 31616, fnv: 0xb02cdbb7cfabcaf5, every_host: true, from: 0x7b50, to: 0x7b80, words: &[0xD507_006B, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EE6_E611, 0x0EEA_EA11, 0x0ED6_D611, 0xBF82_F7AE] },
    Code { len: 45760, fnv: 0xd37ed0027cbb56c5, every_host: true, from: 0x80c0, to: 0x80c8, words: &[0xBF82_0C73] }, // PS_PBR_MATERIAL_CLEARCOAT_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 45760, fnv: 0xd37ed0027cbb56c5, every_host: true, from: 0xb290, to: 0xb2c0, words: &[0xD507_0091, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0F09_0811, 0x0F21_2011, 0x0F23_2211, 0xBF82_F382] },
    Code { len: 37824, fnv: 0xa213ee70d89378a7, every_host: true, from: 0x6b78, to: 0x6b80, words: &[0xBF82_0A05] }, // PS_PBR_MATERIAL_CLEARCOAT_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 37824, fnv: 0xa213ee70d89378a7, every_host: true, from: 0x9390, to: 0x93c0, words: &[0xD507_007C, 0x0000_562A, 0x84A9_2A29, 0x8029_FF29, 0x0100_0000, 0xBF08_2928, 0x8529_F2FF, 0x3ECC_CCCD, 0x0EDC_DC29, 0x0EF6_F629, 0x0EF8_F829, 0xBF82_F5F0] },
    Code { len: 35136, fnv: 0x2645416a37bfe39b, every_host: true, from: 0x6450, to: 0x6458, words: &[0xBF82_092F] }, // PS_PBR_MATERIAL_CLEARCOAT_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 35136, fnv: 0x2645416a37bfe39b, every_host: true, from: 0x8910, to: 0x8940, words: &[0xD507_0082, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EF8_F811, 0x0F01_0011, 0x0F05_0411, 0xBF82_F6C6] },
    Code { len: 43520, fnv: 0xc0adb427982b5ba5, every_host: true, from: 0x7dc0, to: 0x7dc8, words: &[0xBF82_0B03] }, // PS_PBR_MATERIAL_CLEARCOAT_GLINTS_42ad1e50
    Code { len: 43520, fnv: 0xc0adb427982b5ba5, every_host: true, from: 0xa9d0, to: 0xaa00, words: &[0xD507_006B, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED2_D211, 0x0ED4_D411, 0x0ED6_D611, 0xBF82_F4F2] },
    Code { len: 43648, fnv: 0x1ef41fbf2319e988, every_host: true, from: 0x7e68, to: 0x7e70, words: &[0xBF82_0AF9] }, // PS_PBR_MATERIAL_CLEARCOAT_GLINTS_GLOBAL_GLINTS_27310b67
    Code { len: 43648, fnv: 0x1ef41fbf2319e988, every_host: true, from: 0xaa50, to: 0xaa80, words: &[0xD507_006B, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED2_D211, 0x0ED4_D411, 0x0ED6_D611, 0xBF82_F4FC] },
    Code { len: 49792, fnv: 0x31785a68053e57d9, every_host: true, from: 0x8f58, to: 0x8f60, words: &[0xBF82_0CBD] }, // PS_PBR_MATERIAL_CLEARCOAT_GLINTS_UNDERWATER_d91a9f83
    Code { len: 49792, fnv: 0x31785a68053e57d9, every_host: true, from: 0xc250, to: 0xc280, words: &[0xD507_0084, 0x0000_4E26, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0EDE_DE25, 0x0EFA_FA25, 0x0F09_0825, 0xBF82_F338] },
    Code { len: 43840, fnv: 0xfbca78c59ddf2cee, every_host: true, from: 0x7ee8, to: 0x7ef0, words: &[0xBF82_0B09] }, // PS_PBR_MATERIAL_CLEARCOAT_GLINTS_WETNESS_eeda3dd7
    Code { len: 43840, fnv: 0xfbca78c59ddf2cee, every_host: true, from: 0xab10, to: 0xab40, words: &[0xD507_0071, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EDE_DE11, 0x0EE0_E011, 0x0EE2_E211, 0xBF82_F4EC] },
    Code { len: 37440, fnv: 0x0e30f238821db410, every_host: true, from: 0x71a8, to: 0x71b0, words: &[0xBF82_0819] }, // PS_PBR_MATERIAL_CLEARCOAT_GLOBAL_GLINTS_27310b67
    Code { len: 37440, fnv: 0x0e30f238821db410, every_host: true, from: 0x9210, to: 0x9240, words: &[0xD507_0081, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EEE_EE11, 0x0EF0_F011, 0x0F03_0211, 0xBF82_F7DC] },
    Code { len: 25088, fnv: 0xf673a3d479b92116, every_host: true, from: 0x4d50, to: 0x4d58, words: &[0xBF82_051F] }, // PS_PBR_MATERIAL_CLEARCOAT_IRIDESCENCE_42ad1e50
    Code { len: 25088, fnv: 0xf673a3d479b92116, every_host: true, from: 0x61d0, to: 0x6200, words: &[0xD507_0074, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EE2_E211, 0x0EE6_E611, 0x0EE8_E811, 0xBF82_FAD6] },
    Code { len: 39168, fnv: 0x4c2c2190497c2b0a, every_host: true, from: 0x7410, to: 0x7418, words: &[0xBF82_092F] }, // PS_PBR_MATERIAL_CLEARCOAT_IRIDESCENCE_GLOBAL_GLINTS_27310b67
    Code { len: 39168, fnv: 0x4c2c2190497c2b0a, every_host: true, from: 0x98d0, to: 0x9900, words: &[0xD507_0085, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EF8_F811, 0x0EFA_FA11, 0x0F0B_0A11, 0xBF82_F6C6] },
    Code { len: 31488, fnv: 0x4d8e0c4d6d560dca, every_host: true, from: 0x5f64, to: 0x5f6c, words: &[0xBF82_06DA] }, // PS_PBR_MATERIAL_CLEARCOAT_IRIDESCENCE_UNDERWATER_d91a9f83
    Code { len: 31488, fnv: 0x4d8e0c4d6d560dca, every_host: true, from: 0x7ad0, to: 0x7b00, words: &[0xD507_0077, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EE8_E805, 0x0EEC_EC05, 0x0EEE_EE05, 0xBF82_F91B] },
    Code { len: 28672, fnv: 0x33d3a6b6e0412214, every_host: true, from: 0x5824, to: 0x582c, words: &[0xBF82_05EA] }, // PS_PBR_MATERIAL_CLEARCOAT_IRIDESCENCE_WETNESS_eeda3dd7
    Code { len: 28672, fnv: 0x33d3a6b6e0412214, every_host: true, from: 0x6fd0, to: 0x7000, words: &[0xD507_0087, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0F09_0805, 0x0F0D_0C05, 0x0F0F_0E05, 0xBF82_FA0B] },
    Code { len: 32192, fnv: 0x6b29df66cd7be50d, every_host: true, from: 0x5c48, to: 0x5c50, words: &[0xBF82_0851] }, // PS_PBR_MATERIAL_CLEARCOAT_RADIAL_DIFFRACTION_42ad1e50
    Code { len: 32192, fnv: 0x6b29df66cd7be50d, every_host: true, from: 0x7d90, to: 0x7dc0, words: &[0xD507_0077, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EDA_DA11, 0x0EDE_DE11, 0x0EEE_EE11, 0xBF82_F7A4] },
    Code { len: 46336, fnv: 0x2dc9ce51580f7439, every_host: true, from: 0x8328, to: 0x8330, words: &[0xBF82_0C69] }, // PS_PBR_MATERIAL_CLEARCOAT_RADIAL_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 46336, fnv: 0x2dc9ce51580f7439, every_host: true, from: 0xb4d0, to: 0xb500, words: &[0xD507_0082, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0F01_0011, 0x0F03_0211, 0x0F05_0411, 0xBF82_F38C] },
    Code { len: 38336, fnv: 0x3627b3c487bd896e, every_host: true, from: 0x6da8, to: 0x6db0, words: &[0xBF82_09F9] }, // PS_PBR_MATERIAL_CLEARCOAT_RADIAL_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 38336, fnv: 0x3627b3c487bd896e, every_host: true, from: 0x9590, to: 0x95c0, words: &[0xD507_0072, 0x0000_562A, 0x84A9_2A29, 0x8029_FF29, 0x0100_0000, 0xBF08_2928, 0x8529_F2FF, 0x3ECC_CCCD, 0x0EDA_DA29, 0x0EDC_DC29, 0x0EE4_E429, 0xBF82_F5FC] },
    Code { len: 35712, fnv: 0xe3368fa1362382b1, every_host: true, from: 0x6690, to: 0x6698, words: &[0xBF82_092F] }, // PS_PBR_MATERIAL_CLEARCOAT_RADIAL_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 35712, fnv: 0xe3368fa1362382b1, every_host: true, from: 0x8b50, to: 0x8b80, words: &[0xD507_0080, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED4_D411, 0x0EFE_FE11, 0x0F01_0011, 0xBF82_F6C6] },
    Code { len: 29760, fnv: 0xf9f1dfe0cd49f0b7, every_host: true, from: 0x5cbc, to: 0x5cc4, words: &[0xBF82_05D4] }, // PS_PBR_MATERIAL_CLEARCOAT_UNDERWATER_d91a9f83
    Code { len: 29760, fnv: 0xf9f1dfe0cd49f0b7, every_host: true, from: 0x7410, to: 0x7440, words: &[0xD507_0074, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EE2_E205, 0x0EE6_E605, 0x0EE8_E805, 0xBF82_FA21] },
    Code { len: 27072, fnv: 0x741745b2c91a8dd2, every_host: true, from: 0x55ec, to: 0x55f4, words: &[0xBF82_04E8] }, // PS_PBR_MATERIAL_CLEARCOAT_WETNESS_eeda3dd7
    Code { len: 27072, fnv: 0x741745b2c91a8dd2, every_host: true, from: 0x6990, to: 0x69c0, words: &[0xD507_0082, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EF2_F205, 0x0F03_0205, 0x0F05_0405, 0xBF82_FB0D] },
    Code { len: 26624, fnv: 0x12a77bd3807e2b54, every_host: true, from: 0x5110, to: 0x5118, words: &[0xBF82_05AF] }, // PS_PBR_MATERIAL_DIFFRACTION_42ad1e50
    Code { len: 26624, fnv: 0x12a77bd3807e2b54, every_host: true, from: 0x67d0, to: 0x6800, words: &[0xD507_006B, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ECA_CA11, 0x0ED4_D411, 0x0ED6_D611, 0xBF82_FA46] },
    Code { len: 41664, fnv: 0x300d239be387f4c2, every_host: true, from: 0x790c, to: 0x7914, words: &[0xBF82_0A60] }, // PS_PBR_MATERIAL_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 41664, fnv: 0x300d239be387f4c2, every_host: true, from: 0xa290, to: 0xa2c0, words: &[0xD507_007E, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED8_D811, 0x0EDA_DA11, 0x0EFC_FC11, 0xBF82_F595] },
    Code { len: 32960, fnv: 0xdf91239bde184d5f, every_host: true, from: 0x62f4, to: 0x62fc, words: &[0xBF82_0766] }, // PS_PBR_MATERIAL_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 32960, fnv: 0xdf91239bde184d5f, every_host: true, from: 0x8090, to: 0x80c0, words: &[0xD507_0075, 0x0000_5E2E, 0x84AD_2E2D, 0x802D_FF2D, 0x0100_0000, 0xBF08_2D2C, 0x852D_F2FF, 0x3ECC_CCCD, 0x0EE4_E42D, 0x0EE8_E82D, 0x0EEA_EA2D, 0xBF82_F88F] },
    Code { len: 30208, fnv: 0x79e3c26a0ed6f40d, every_host: true, from: 0x5b98, to: 0x5ba0, words: &[0xBF82_068D] }, // PS_PBR_MATERIAL_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 30208, fnv: 0x79e3c26a0ed6f40d, every_host: true, from: 0x75d0, to: 0x7600, words: &[0xD507_0083, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EEE_EE11, 0x0F05_0411, 0x0F07_0611, 0xBF82_F968] },
    Code { len: 22080, fnv: 0x8ac79d217069565d, every_host: true, from: 0x47d8, to: 0x47e0, words: &[0xBF82_038D] }, // PS_PBR_MATERIAL_EMISSIVE_42ad1e50
    Code { len: 22080, fnv: 0x8ac79d217069565d, every_host: true, from: 0x5610, to: 0x5640, words: &[0xD507_0064, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EBC_BC11, 0x0EC6_C611, 0x0EC8_C811, 0xBF82_FC68] },
    Code { len: 25408, fnv: 0x2b69b6f2d33a1e02, every_host: true, from: 0x4d28, to: 0x4d30, words: &[0xBF82_0579] }, // PS_PBR_MATERIAL_EMISSIVE_DIFFRACTION_42ad1e50
    Code { len: 25408, fnv: 0x2b69b6f2d33a1e02, every_host: true, from: 0x6310, to: 0x6340, words: &[0xD507_0067, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EC4_C411, 0x0ECC_CC11, 0x0ECE_CE11, 0xBF82_FA7C] },
    Code { len: 39424, fnv: 0xd284f78078e19a6c, every_host: true, from: 0x7398, to: 0x73a0, words: &[0xBF82_098D] }, // PS_PBR_MATERIAL_EMISSIVE_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 39424, fnv: 0xd284f78078e19a6c, every_host: true, from: 0x99d0, to: 0x9a00, words: &[0xD507_007C, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED8_D811, 0x0EDC_DC11, 0x0EF8_F811, 0xBF82_F668] },
    Code { len: 31808, fnv: 0xc1bd79d0febeacef, every_host: true, from: 0x5f4c, to: 0x5f54, words: &[0xBF82_0730] }, // PS_PBR_MATERIAL_EMISSIVE_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 31808, fnv: 0xc1bd79d0febeacef, every_host: true, from: 0x7c10, to: 0x7c40, words: &[0xD507_006F, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0ED4_D405, 0x0ED6_D605, 0x0EDE_DE05, 0xBF82_F8C5] },
    Code { len: 29120, fnv: 0x10a194453e30e1be, every_host: true, from: 0x5814, to: 0x581c, words: &[0xBF82_065E] }, // PS_PBR_MATERIAL_EMISSIVE_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 29120, fnv: 0x10a194453e30e1be, every_host: true, from: 0x7190, to: 0x71c0, words: &[0xD507_0071, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EC2_C205, 0x0EDE_DE05, 0x0EE2_E205, 0xBF82_F997] },
    Code { len: 37184, fnv: 0x0107b9e0d8047db2, every_host: true, from: 0x7024, to: 0x702c, words: &[0xBF82_083A] }, // PS_PBR_MATERIAL_EMISSIVE_GLOBAL_GLINTS_27310b67
    Code { len: 37184, fnv: 0x0107b9e0d8047db2, every_host: true, from: 0x9110, to: 0x9140, words: &[0xD507_0074, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EEC_EC11, 0x0EEA_EA11, 0x0EE8_E811, 0xBF82_F7BB] },
    Code { len: 23552, fnv: 0x1c8e5b34b4af6eda, every_host: true, from: 0x4a10, to: 0x4a18, words: &[0xBF82_046F] }, // PS_PBR_MATERIAL_EMISSIVE_RETROREFLECTION_42ad1e50
    Code { len: 23552, fnv: 0x1c8e5b34b4af6eda, every_host: true, from: 0x5bd0, to: 0x5c00, words: &[0xD507_006A, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EC8_C811, 0x0ECC_CC11, 0x0ED4_D411, 0xBF82_FB86] },
    Code { len: 37696, fnv: 0x358a140cbd743e81, every_host: true, from: 0x70c0, to: 0x70c8, words: &[0xBF82_0893] }, // PS_PBR_MATERIAL_EMISSIVE_RETROREFLECTION_GLOBAL_GLINTS_27310b67
    Code { len: 37696, fnv: 0x358a140cbd743e81, every_host: true, from: 0x9310, to: 0x9340, words: &[0xD507_0080, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EEE_EE11, 0x0EF2_F211, 0x0F01_0011, 0xBF82_F762] },
    Code { len: 29632, fnv: 0x4c8464eef2982587, every_host: true, from: 0x5b38, to: 0x5b40, words: &[0xBF82_0615] }, // PS_PBR_MATERIAL_EMISSIVE_RETROREFLECTION_UNDERWATER_d91a9f83
    Code { len: 29632, fnv: 0x4c8464eef2982587, every_host: true, from: 0x7390, to: 0x73c0, words: &[0xD507_0069, 0x0000_4E26, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0ECE_CE25, 0x0ED0_D025, 0x0ED2_D225, 0xBF82_F9E0] },
    Code { len: 27264, fnv: 0x9e47c0c2718b297d, every_host: true, from: 0x5510, to: 0x5518, words: &[0xBF82_054F] }, // PS_PBR_MATERIAL_EMISSIVE_RETROREFLECTION_WETNESS_eeda3dd7
    Code { len: 27264, fnv: 0x9e47c0c2718b297d, every_host: true, from: 0x6a50, to: 0x6a80, words: &[0xD507_0079, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EEC_EC11, 0x0EF0_F011, 0x0EF2_F211, 0xBF82_FAA6] },
    Code { len: 28480, fnv: 0xf768e7b0c5606353, every_host: true, from: 0x5a14, to: 0x5a1c, words: &[0xBF82_053E] }, // PS_PBR_MATERIAL_EMISSIVE_UNDERWATER_d91a9f83
    Code { len: 28480, fnv: 0xf768e7b0c5606353, every_host: true, from: 0x6f10, to: 0x6f40, words: &[0xD507_006A, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0ECE_CE05, 0x0ED2_D205, 0x0ED4_D405, 0xBF82_FAB7] },
    Code { len: 25728, fnv: 0xbb9c00a1b5cd87b9, every_host: true, from: 0x52c4, to: 0x52cc, words: &[0xBF82_0462] }, // PS_PBR_MATERIAL_EMISSIVE_WETNESS_eeda3dd7
    Code { len: 25728, fnv: 0xbb9c00a1b5cd87b9, every_host: true, from: 0x6450, to: 0x6480, words: &[0xD507_0077, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EE2_E205, 0x0EEC_EC05, 0x0EEE_EE05, 0xBF82_FB93] },
    Code { len: 31168, fnv: 0xb64542ad6fd0dcc4, every_host: true, from: 0x6124, to: 0x612c, words: &[0xBF82_061A] }, // PS_PBR_MATERIAL_EYE_42ad1e50
    Code { len: 31168, fnv: 0xb64542ad6fd0dcc4, every_host: true, from: 0x7990, to: 0x79c0, words: &[0xD507_0098, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0F2D_2C05, 0x0F2F_2E05, 0x0F31_3005, 0xBF82_F9DB] },
    Code { len: 51328, fnv: 0x29736addc848dc1e, every_host: true, from: 0x95e4, to: 0x95ec, words: &[0xBF82_0C9A] }, // PS_PBR_MATERIAL_EYE_GLOBAL_GLINTS_27310b67
    Code { len: 51328, fnv: 0x29736addc848dc1e, every_host: true, from: 0xc850, to: 0xc880, words: &[0xD507_00BB, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0F81_8011, 0x0F7F_7E11, 0x0F77_7611, 0xBF82_F35B] },
    Code { len: 34816, fnv: 0x2f065d63a324bd02, every_host: true, from: 0x67dc, to: 0x67e4, words: &[0xBF82_07FC] }, // PS_PBR_MATERIAL_EYE_RETROREFLECTION_42ad1e50
    Code { len: 34816, fnv: 0x2f065d63a324bd02, every_host: true, from: 0x87d0, to: 0x8800, words: &[0xD507_009D, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0F37_3605, 0x0F39_3805, 0x0F3B_3A05, 0xBF82_F7F9] },
    Code { len: 58112, fnv: 0xa2ff11720ee549cd, every_host: true, from: 0xa0f0, to: 0xa0f8, words: &[0xBF82_1077] }, // PS_PBR_MATERIAL_EYE_RETROREFLECTION_GLOBAL_GLINTS_27310b67
    Code { len: 58112, fnv: 0xa2ff11720ee549cd, every_host: true, from: 0xe2d0, to: 0xe300, words: &[0xD507_00C7, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0F6D_6C11, 0x0F87_8611, 0x0F8F_8E11, 0xBF82_EF7E] },
    Code { len: 41088, fnv: 0x13392c78652fb334, every_host: true, from: 0x799c, to: 0x79a4, words: &[0xBF82_09AC] }, // PS_PBR_MATERIAL_EYE_RETROREFLECTION_UNDERWATER_d91a9f83
    Code { len: 41088, fnv: 0x13392c78652fb334, every_host: true, from: 0xa050, to: 0xa080, words: &[0xD507_00AE, 0x0000_562A, 0x84A9_2A29, 0x8029_FF29, 0x0100_0000, 0xBF08_2928, 0x8529_F2FF, 0x3ECC_CCCD, 0x0F51_5029, 0x0F5B_5A29, 0x0F5D_5C29, 0xBF82_F649] },
    Code { len: 35136, fnv: 0x0af5913e8a04d5a8, every_host: true, from: 0x6924, to: 0x692c, words: &[0xBF82_07FA] }, // PS_PBR_MATERIAL_EYE_RETROREFLECTION_WETNESS_eeda3dd7
    Code { len: 35136, fnv: 0x0af5913e8a04d5a8, every_host: true, from: 0x8910, to: 0x8940, words: &[0xD507_009D, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0F37_3605, 0x0F39_3805, 0x0F3B_3A05, 0xBF82_F7FB] },
    Code { len: 37504, fnv: 0xf76117ed4220109d, every_host: true, from: 0x731c, to: 0x7324, words: &[0xBF82_07CC] }, // PS_PBR_MATERIAL_EYE_UNDERWATER_d91a9f83
    Code { len: 37504, fnv: 0xf76117ed4220109d, every_host: true, from: 0x9250, to: 0x9280, words: &[0xD507_00A4, 0x0000_562A, 0x84A9_2A29, 0x8029_FF29, 0x0100_0000, 0xBF08_2928, 0x8529_F2FF, 0x3ECC_CCCD, 0x0F3D_3C29, 0x0F41_4029, 0x0F49_4829, 0xBF82_F829] },
    Code { len: 31552, fnv: 0x73ac64b62816c15c, every_host: true, from: 0x627c, to: 0x6284, words: &[0xBF82_0624] }, // PS_PBR_MATERIAL_EYE_WETNESS_eeda3dd7
    Code { len: 31552, fnv: 0x73ac64b62816c15c, every_host: true, from: 0x7b10, to: 0x7b40, words: &[0xD507_0098, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0F2D_2C05, 0x0F2F_2E05, 0x0F31_3005, 0xBF82_F9D1] },
    Code { len: 40128, fnv: 0x177d22efd8a88818, every_host: true, from: 0x7380, to: 0x7388, words: &[0xBF82_0A43] }, // PS_PBR_MATERIAL_GLINTS_42ad1e50
    Code { len: 40128, fnv: 0x177d22efd8a88818, every_host: true, from: 0x9c90, to: 0x9cc0, words: &[0xD507_0071, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED6_D611, 0x0EDA_DA11, 0x0EE2_E211, 0xBF82_F5B2] },
    Code { len: 40320, fnv: 0x0e134c9ee18b8b6c, every_host: true, from: 0x7428, to: 0x7430, words: &[0xBF82_0A49] }, // PS_PBR_MATERIAL_GLINTS_GLOBAL_GLINTS_27310b67
    Code { len: 40320, fnv: 0x0e134c9ee18b8b6c, every_host: true, from: 0x9d50, to: 0x9d80, words: &[0xD507_0071, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED6_D611, 0x0EDA_DA11, 0x0EE2_E211, 0xBF82_F5AC] },
    Code { len: 46464, fnv: 0x68acbaf4efa9464e, every_host: true, from: 0x8560, to: 0x8568, words: &[0xBF82_0BFB] }, // PS_PBR_MATERIAL_GLINTS_UNDERWATER_d91a9f83
    Code { len: 46464, fnv: 0x68acbaf4efa9464e, every_host: true, from: 0xb550, to: 0xb580, words: &[0xD507_0078, 0x0000_4E26, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0EE4_E425, 0x0EEE_EE25, 0x0EF0_F025, 0xBF82_F3FA] },
    Code { len: 40384, fnv: 0xb06d0b64a93c6224, every_host: true, from: 0x7460, to: 0x7468, words: &[0xBF82_0A4B] }, // PS_PBR_MATERIAL_GLINTS_WETNESS_eeda3dd7
    Code { len: 40384, fnv: 0xb06d0b64a93c6224, every_host: true, from: 0x9d90, to: 0x9dc0, words: &[0xD507_005C, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EB4_B411, 0x0EB6_B611, 0x0EB8_B811, 0xBF82_F5AA] },
    Code { len: 21760, fnv: 0xe1e05e40559b7683, every_host: true, from: 0x4890, to: 0x4898, words: &[0xBF82_030F] }, // PS_PBR_MATERIAL_HAIR_42ad1e50
    Code { len: 21760, fnv: 0xe1e05e40559b7683, every_host: true, from: 0x54d0, to: 0x5500, words: &[0xD507_0078, 0x0000_2610, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EF0_F011, 0x0EEE_EE11, 0x0ED4_D411, 0xBF82_FCE6] },
    Code { len: 23616, fnv: 0x105fd93d0d443d0a, every_host: true, from: 0x4e50, to: 0x4e58, words: &[0xBF82_036F] }, // PS_PBR_MATERIAL_HAIR_GLOBAL_GLINTS_27310b67
    Code { len: 23616, fnv: 0x105fd93d0d443d0a, every_host: true, from: 0x5c10, to: 0x5c40, words: &[0xD507_0078, 0x0000_2610, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EF0_F011, 0x0EE8_E811, 0x0ED0_D011, 0xBF82_FC86] },
    Code { len: 28096, fnv: 0xef7e8a8226c89f21, every_host: true, from: 0x5a80, to: 0x5a88, words: &[0xBF82_04C3] }, // PS_PBR_MATERIAL_HAIR_UNDERWATER_d91a9f83
    Code { len: 28096, fnv: 0xef7e8a8226c89f21, every_host: true, from: 0x6d90, to: 0x6dc0, words: &[0xD507_007D, 0x0000_4E24, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0EFA_FA25, 0x0EF8_F825, 0x0EF6_F625, 0xBF82_FB32] },
    Code { len: 23616, fnv: 0xc66556ce47f13ac2, every_host: true, from: 0x4e70, to: 0x4e78, words: &[0xBF82_0367] }, // PS_PBR_MATERIAL_HAIR_WETNESS_eeda3dd7
    Code { len: 23616, fnv: 0xc66556ce47f13ac2, every_host: true, from: 0x5c10, to: 0x5c40, words: &[0xD507_0080, 0x0000_2610, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0F01_0011, 0x0F05_0411, 0x0F07_0611, 0xBF82_FC8E] },
    Code { len: 22272, fnv: 0x4fe51f67b5ead755, every_host: true, from: 0x4348, to: 0x4350, words: &[0xBF82_04E1] }, // PS_PBR_MATERIAL_HAZE_42ad1e50
    Code { len: 22272, fnv: 0x4fe51f67b5ead755, every_host: true, from: 0x56d0, to: 0x5700, words: &[0xD507_0059, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EAE_AE11, 0x0EB0_B011, 0x0EB2_B211, 0xBF82_FB14] },
    Code { len: 25728, fnv: 0x9d5988fdc59f4ada, every_host: true, from: 0x4db0, to: 0x4db8, words: &[0xBF82_05A7] }, // PS_PBR_MATERIAL_HAZE_GLOBAL_GLINTS_27310b67
    Code { len: 25728, fnv: 0x9d5988fdc59f4ada, every_host: true, from: 0x6450, to: 0x6480, words: &[0xD507_006A, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EC8_C811, 0x0ED2_D211, 0x0ED4_D411, 0xBF82_FA4E] },
    Code { len: 28608, fnv: 0xa2c9b892a387f84d, every_host: true, from: 0x5508, to: 0x5510, words: &[0xBF82_06A1] }, // PS_PBR_MATERIAL_HAZE_UNDERWATER_d91a9f83
    Code { len: 28608, fnv: 0xa2c9b892a387f84d, every_host: true, from: 0x6f90, to: 0x6fc0, words: &[0xD507_0063, 0x0000_4E26, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0EC0_C025, 0x0EC4_C425, 0x0EC6_C625, 0xBF82_F954] },
    Code { len: 25792, fnv: 0x2c1ca0fa7235c9d4, every_host: true, from: 0x4de0, to: 0x4de8, words: &[0xBF82_05AB] }, // PS_PBR_MATERIAL_HAZE_WETNESS_eeda3dd7
    Code { len: 25792, fnv: 0x2c1ca0fa7235c9d4, every_host: true, from: 0x6490, to: 0x64c0, words: &[0xD507_0064, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EC4_C411, 0x0EC6_C611, 0x0EC8_C811, 0xBF82_FA4A] },
    Code { len: 23488, fnv: 0x3049a7540aedeb37, every_host: true, from: 0x4988, to: 0x4990, words: &[0xBF82_0481] }, // PS_PBR_MATERIAL_IRIDESCENCE_42ad1e50
    Code { len: 23488, fnv: 0x3049a7540aedeb37, every_host: true, from: 0x5b90, to: 0x5bc0, words: &[0xD507_0066, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EC0_C011, 0x0ECA_CA11, 0x0ECC_CC11, 0xBF82_FB74] },
    Code { len: 40000, fnv: 0x842b24147d469019, every_host: true, from: 0x7364, to: 0x736c, words: &[0xBF82_0A2A] }, // PS_PBR_MATERIAL_IRIDESCENCE_GLOBAL_GLINTS_27310b67
    Code { len: 40000, fnv: 0x842b24147d469019, every_host: true, from: 0x9c10, to: 0x9c40, words: &[0xD507_0076, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EF0_F011, 0x0EEE_EE11, 0x0EEC_EC11, 0xBF82_F5CB] },
    Code { len: 29888, fnv: 0x63c7671957ee7d48, every_host: true, from: 0x5ba4, to: 0x5bac, words: &[0xBF82_063A] }, // PS_PBR_MATERIAL_IRIDESCENCE_UNDERWATER_d91a9f83
    Code { len: 29888, fnv: 0x63c7671957ee7d48, every_host: true, from: 0x7490, to: 0x74c0, words: &[0xD507_006A, 0x0000_5E2E, 0x84AD_2E2D, 0x802D_FF2D, 0x0100_0000, 0xBF08_2D2C, 0x852D_F2FF, 0x3ECC_CCCD, 0x0ECE_CE2D, 0x0ED2_D22D, 0x0ED4_D42D, 0xBF82_F9BB] },
    Code { len: 28544, fnv: 0x383339d8c512e044, every_host: true, from: 0x5618, to: 0x5620, words: &[0xBF82_064D] }, // PS_PBR_MATERIAL_IRIDESCENCE_WETNESS_eeda3dd7
    Code { len: 28544, fnv: 0x383339d8c512e044, every_host: true, from: 0x6f50, to: 0x6f80, words: &[0xD507_0078, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EE4_E411, 0x0EEE_EE11, 0x0EF0_F011, 0xBF82_F9A8] },
    Code { len: 26432, fnv: 0x9431cc1cea695686, every_host: true, from: 0x5030, to: 0x5038, words: &[0xBF82_05B7] }, // PS_PBR_MATERIAL_RADIAL_DIFFRACTION_42ad1e50
    Code { len: 26432, fnv: 0x9431cc1cea695686, every_host: true, from: 0x6710, to: 0x6740, words: &[0xD507_0068, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ECA_CA11, 0x0ECE_CE11, 0x0ED0_D011, 0xBF82_FA3E] },
    Code { len: 41344, fnv: 0x36b9e73c5195dc49, every_host: true, from: 0x77f4, to: 0x77fc, words: &[0xBF82_0A56] }, // PS_PBR_MATERIAL_RADIAL_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 41344, fnv: 0x36b9e73c5195dc49, every_host: true, from: 0xa150, to: 0xa180, words: &[0xD507_0065, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EC6_C611, 0x0EC8_C811, 0x0ECA_CA11, 0xBF82_F59F] },
    Code { len: 32640, fnv: 0x9ce088e47b3b07dc, every_host: true, from: 0x621c, to: 0x6224, words: &[0xBF82_074C] }, // PS_PBR_MATERIAL_RADIAL_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 32640, fnv: 0x9ce088e47b3b07dc, every_host: true, from: 0x7f50, to: 0x7f80, words: &[0xD507_006A, 0x0000_5E2E, 0x84AD_2E2D, 0x802D_FF2D, 0x0100_0000, 0xBF08_2D2C, 0x852D_F2FF, 0x3ECC_CCCD, 0x0ECA_CA2D, 0x0ED2_D22D, 0x0ED4_D42D, 0xBF82_F8A9] },
    Code { len: 30016, fnv: 0x076555ec0e371d6d, every_host: true, from: 0x5af8, to: 0x5b00, words: &[0xBF82_0685] }, // PS_PBR_MATERIAL_RADIAL_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 30016, fnv: 0x076555ec0e371d6d, every_host: true, from: 0x7510, to: 0x7540, words: &[0xD507_007A, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EE8_E811, 0x0EF2_F211, 0x0EF4_F411, 0xBF82_F970] },
    Code { len: 23040, fnv: 0x25b4d4bfef4c8a0e, every_host: true, from: 0x48a8, to: 0x48b0, words: &[0xBF82_0449] }, // PS_PBR_MATERIAL_RETROREFLECTION_42ad1e50
    Code { len: 23040, fnv: 0x25b4d4bfef4c8a0e, every_host: true, from: 0x59d0, to: 0x5a00, words: &[0xD507_0067, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EC2_C211, 0x0EC6_C611, 0x0ECE_CE11, 0xBF82_FBAC] },
    Code { len: 28224, fnv: 0xd36d6594fa82659a, every_host: true, from: 0x5238, to: 0x5240, words: &[0xBF82_06F5] }, // PS_PBR_MATERIAL_RETROREFLECTION_DIFFRACTION_42ad1e50
    Code { len: 28224, fnv: 0xd36d6594fa82659a, every_host: true, from: 0x6e10, to: 0x6e40, words: &[0xD507_006C, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ECC_CC11, 0x0ED0_D011, 0x0ED8_D811, 0xBF82_F900] },
    Code { len: 42048, fnv: 0xe448211352e9412f, every_host: true, from: 0x7840, to: 0x7848, words: &[0xBF82_0AF3] }, // PS_PBR_MATERIAL_RETROREFLECTION_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 42048, fnv: 0xe448211352e9412f, every_host: true, from: 0xa410, to: 0xa440, words: &[0xD507_006E, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ECE_CE11, 0x0ED6_D611, 0x0EDC_DC11, 0xBF82_F502] },
    Code { len: 34176, fnv: 0x6a7b3e877eec9d51, every_host: true, from: 0x6350, to: 0x6358, words: &[0xBF82_087F] }, // PS_PBR_MATERIAL_RETROREFLECTION_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 34176, fnv: 0x6a7b3e877eec9d51, every_host: true, from: 0x8550, to: 0x8580, words: &[0xD507_006B, 0x0000_4E26, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0ED2_D225, 0x0ED4_D425, 0x0ED6_D625, 0xBF82_F776] },
    Code { len: 31872, fnv: 0xbf9bb20fee2ad7ca, every_host: true, from: 0x5d34, to: 0x5d3c, words: &[0xBF82_07C6] }, // PS_PBR_MATERIAL_RETROREFLECTION_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 31872, fnv: 0xbf9bb20fee2ad7ca, every_host: true, from: 0x7c50, to: 0x7c80, words: &[0xD507_0073, 0x0000_2611, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ECC_CC11, 0x0EE6_E611, 0x0EE2_E211, 0xBF82_F82F] },
    Code { len: 37184, fnv: 0x760f35d42299455c, every_host: true, from: 0x6f88, to: 0x6f90, words: &[0xBF82_0861] }, // PS_PBR_MATERIAL_RETROREFLECTION_GLOBAL_GLINTS_27310b67
    Code { len: 37184, fnv: 0x760f35d42299455c, every_host: true, from: 0x9110, to: 0x9140, words: &[0xD507_0074, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED0_D011, 0x0EE2_E211, 0x0EE8_E811, 0xBF82_F794] },
    Code { len: 29312, fnv: 0xd9b89a60cc19cb48, every_host: true, from: 0x5a80, to: 0x5a88, words: &[0xBF82_05F3] }, // PS_PBR_MATERIAL_RETROREFLECTION_UNDERWATER_d91a9f83
    Code { len: 29312, fnv: 0xd9b89a60cc19cb48, every_host: true, from: 0x7250, to: 0x7280, words: &[0xD507_0066, 0x0000_4E26, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0EC8_C825, 0x0ECA_CA25, 0x0ECC_CC25, 0xBF82_FA02] },
    Code { len: 26752, fnv: 0xfacd893c75a68203, every_host: true, from: 0x53c0, to: 0x53c8, words: &[0xBF82_0523] }, // PS_PBR_MATERIAL_RETROREFLECTION_WETNESS_eeda3dd7
    Code { len: 26752, fnv: 0xfacd893c75a68203, every_host: true, from: 0x6850, to: 0x6880, words: &[0xD507_0076, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EE6_E611, 0x0EEA_EA11, 0x0EEC_EC11, 0xBF82_FAD2] },
    Code { len: 24384, fnv: 0xc395ce5008da32d6, every_host: true, from: 0x4e08, to: 0x4e10, words: &[0xBF82_0441] }, // PS_PBR_MATERIAL_SHEEN_42ad1e50
    Code { len: 24384, fnv: 0xc395ce5008da32d6, every_host: true, from: 0x5f10, to: 0x5f40, words: &[0xD507_006D, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED6_D611, 0x0ED8_D811, 0x0EDA_DA11, 0xBF82_FBB4] },
    Code { len: 25792, fnv: 0xbbafe403b0f50e4e, every_host: true, from: 0x532c, to: 0x5334, words: &[0xBF82_0458] }, // PS_PBR_MATERIAL_SHEEN_ANISOTROPY_42ad1e50
    Code { len: 25792, fnv: 0xbbafe403b0f50e4e, every_host: true, from: 0x6490, to: 0x64c0, words: &[0xD507_0073, 0x0000_2611, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EDC_DC11, 0x0EE6_E611, 0x0EE4_E411, 0xBF82_FB9D] },
    Code { len: 40896, fnv: 0x5341b49c2ce0b7f0, every_host: true, from: 0x7b54, to: 0x7b5c, words: &[0xBF82_090E] }, // PS_PBR_MATERIAL_SHEEN_ANISOTROPY_GLOBAL_GLINTS_27310b67
    Code { len: 40896, fnv: 0x5341b49c2ce0b7f0, every_host: true, from: 0x9f90, to: 0x9fc0, words: &[0xD507_0091, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0F27_2611, 0x0F25_2411, 0x0F23_2211, 0xBF82_F6E7] },
    Code { len: 26240, fnv: 0x80a11fa7ebf4deb9, every_host: true, from: 0x5498, to: 0x54a0, words: &[0xBF82_046D] }, // PS_PBR_MATERIAL_SHEEN_ANISOTROPY_SSS_42ad1e50
    Code { len: 26240, fnv: 0x80a11fa7ebf4deb9, every_host: true, from: 0x6650, to: 0x6680, words: &[0xD507_0083, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EFA_FA11, 0x0F05_0411, 0x0F07_0611, 0xBF82_FB88] },
    Code { len: 41728, fnv: 0xf81fde28b58871d9, every_host: true, from: 0x7e34, to: 0x7e3c, words: &[0xBF82_0926] }, // PS_PBR_MATERIAL_SHEEN_ANISOTROPY_SSS_GLOBAL_GLINTS_27310b67
    Code { len: 41728, fnv: 0xf81fde28b58871d9, every_host: true, from: 0xa2d0, to: 0xa300, words: &[0xD507_0097, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0F35_3411, 0x0F33_3211, 0x0F2F_2E11, 0xBF82_F6CF] },
    Code { len: 32512, fnv: 0xbd98ba446515eff4, every_host: true, from: 0x667c, to: 0x6684, words: &[0xBF82_0614] }, // PS_PBR_MATERIAL_SHEEN_ANISOTROPY_SSS_UNDERWATER_d91a9f83
    Code { len: 32512, fnv: 0xbd98ba446515eff4, every_host: true, from: 0x7ed0, to: 0x7f00, words: &[0xD507_0089, 0x0000_5E2E, 0x84AD_2E2D, 0x802D_FF2D, 0x0100_0000, 0xBF08_2D2C, 0x852D_F2FF, 0x3ECC_CCCD, 0x0F0D_0C2D, 0x0F11_102D, 0x0F13_122D, 0xBF82_F9E1] },
    Code { len: 29824, fnv: 0x6950430733a5c6ec, every_host: true, from: 0x5f50, to: 0x5f58, words: &[0xBF82_053F] }, // PS_PBR_MATERIAL_SHEEN_ANISOTROPY_SSS_WETNESS_eeda3dd7
    Code { len: 29824, fnv: 0x6950430733a5c6ec, every_host: true, from: 0x7450, to: 0x7480, words: &[0xD507_0096, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0F21_2011, 0x0F2B_2A11, 0x0F2D_2C11, 0xBF82_FAB6] },
    Code { len: 31808, fnv: 0xe62539a71d1ba490, every_host: true, from: 0x63fc, to: 0x6404, words: &[0xBF82_0604] }, // PS_PBR_MATERIAL_SHEEN_ANISOTROPY_UNDERWATER_d91a9f83
    Code { len: 31808, fnv: 0xe62539a71d1ba490, every_host: true, from: 0x7c10, to: 0x7c40, words: &[0xD507_0082, 0x0000_5E2E, 0x84AD_2E2D, 0x802D_FF2D, 0x0100_0000, 0xBF08_2D2C, 0x852D_F2FF, 0x3ECC_CCCD, 0x0EFE_FE2D, 0x0F03_022D, 0x0F05_042D, 0xBF82_F9F1] },
    Code { len: 29504, fnv: 0x2fb25a01775b7455, every_host: true, from: 0x5df4, to: 0x5dfc, words: &[0xBF82_0546] }, // PS_PBR_MATERIAL_SHEEN_ANISOTROPY_WETNESS_eeda3dd7
    Code { len: 29504, fnv: 0x2fb25a01775b7455, every_host: true, from: 0x7310, to: 0x7340, words: &[0xD507_0085, 0x0000_2611, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EFE_FE11, 0x0F0B_0A11, 0x0F01_0011, 0xBF82_FAAF] },
    Code { len: 39424, fnv: 0xca464f69d88383f2, every_host: true, from: 0x7624, to: 0x762c, words: &[0xBF82_08EA] }, // PS_PBR_MATERIAL_SHEEN_GLOBAL_GLINTS_27310b67
    Code { len: 39424, fnv: 0xca464f69d88383f2, every_host: true, from: 0x99d0, to: 0x9a00, words: &[0xD507_0079, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED0_D011, 0x0ED6_D611, 0x0EF2_F211, 0xBF82_F70B] },
    Code { len: 26048, fnv: 0x4e81b3035e5970d6, every_host: true, from: 0x5080, to: 0x5088, words: &[0xBF82_0543] }, // PS_PBR_MATERIAL_SHEEN_IRIDESCENCE_42ad1e50
    Code { len: 26048, fnv: 0x4e81b3035e5970d6, every_host: true, from: 0x6590, to: 0x65c0, words: &[0xD507_006D, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ECE_CE11, 0x0ED8_D811, 0x0EDA_DA11, 0xBF82_FAB2] },
    Code { len: 41152, fnv: 0xe948b799550ff7f2, every_host: true, from: 0x78cc, to: 0x78d4, words: &[0xBF82_09F0] }, // PS_PBR_MATERIAL_SHEEN_IRIDESCENCE_GLOBAL_GLINTS_27310b67
    Code { len: 41152, fnv: 0xe948b799550ff7f2, every_host: true, from: 0xa090, to: 0xa0c0, words: &[0xD507_007C, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED0_D011, 0x0ED4_D411, 0x0EF8_F811, 0xBF82_F605] },
    Code { len: 32256, fnv: 0x80be1bff5c1fd7a4, every_host: true, from: 0x61bc, to: 0x61c4, words: &[0xBF82_0704] }, // PS_PBR_MATERIAL_SHEEN_IRIDESCENCE_UNDERWATER_d91a9f83
    Code { len: 32256, fnv: 0x80be1bff5c1fd7a4, every_host: true, from: 0x7dd0, to: 0x7e00, words: &[0xD507_006E, 0x0000_5E2E, 0x84AD_2E2D, 0x802D_FF2D, 0x0100_0000, 0xBF08_2D2C, 0x852D_F2FF, 0x3ECC_CCCD, 0x0ED2_D22D, 0x0EDA_DA2D, 0x0EDC_DC2D, 0xBF82_F8F1] },
    Code { len: 29696, fnv: 0xac7cb81a1c3a3948, every_host: true, from: 0x5b28, to: 0x5b30, words: &[0xBF82_0629] }, // PS_PBR_MATERIAL_SHEEN_IRIDESCENCE_WETNESS_eeda3dd7
    Code { len: 29696, fnv: 0xac7cb81a1c3a3948, every_host: true, from: 0x73d0, to: 0x7400, words: &[0xD507_007F, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EEC_EC11, 0x0EFC_FC11, 0x0EFE_FE11, 0xBF82_F9CC] },
    Code { len: 30464, fnv: 0x1270e7fbfe5c3e29, every_host: true, from: 0x5f34, to: 0x5f3c, words: &[0xBF82_05E6] }, // PS_PBR_MATERIAL_SHEEN_UNDERWATER_d91a9f83
    Code { len: 30464, fnv: 0x1270e7fbfe5c3e29, every_host: true, from: 0x76d0, to: 0x7700, words: &[0xD507_006F, 0x0000_5E2E, 0x84AD_2E2D, 0x802D_FF2D, 0x0100_0000, 0xBF08_2D2C, 0x852D_F2FF, 0x3ECC_CCCD, 0x0ED4_D42D, 0x0EDC_DC2D, 0x0EDE_DE2D, 0xBF82_FA0F] },
    Code { len: 28160, fnv: 0x47bcf1a10696291f, every_host: true, from: 0x590c, to: 0x5914, words: &[0xBF82_0530] }, // PS_PBR_MATERIAL_SHEEN_WETNESS_eeda3dd7
    Code { len: 28160, fnv: 0x47bcf1a10696291f, every_host: true, from: 0x6dd0, to: 0x6e00, words: &[0xD507_0074, 0x0000_2611, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EDC_DC11, 0x0EE8_E811, 0x0EDE_DE11, 0xBF82_FAC5] },
    Code { len: 25408, fnv: 0x94d28a6754ef08c3, every_host: true, from: 0x5348, to: 0x5350, words: &[0xBF82_03F1] }, // PS_PBR_MATERIAL_SKIN_42ad1e50
    Code { len: 25408, fnv: 0x94d28a6754ef08c3, every_host: true, from: 0x6310, to: 0x6340, words: &[0xD507_0077, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED6_D611, 0x0EEC_EC11, 0x0EEE_EE11, 0xBF82_FC04] },
    Code { len: 28864, fnv: 0xd9aa69a4c8ab8898, every_host: true, from: 0x5d60, to: 0x5d68, words: &[0xBF82_04CB] }, // PS_PBR_MATERIAL_SKIN_GLOBAL_GLINTS_27310b67
    Code { len: 28864, fnv: 0xd9aa69a4c8ab8898, every_host: true, from: 0x7090, to: 0x70c0, words: &[0xD507_0086, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0F01_0011, 0x0F0B_0A11, 0x0F0D_0C11, 0xBF82_FB2A] },
    Code { len: 31744, fnv: 0x64091e46379b2f7d, every_host: true, from: 0x6548, to: 0x6550, words: &[0xBF82_05A1] }, // PS_PBR_MATERIAL_SKIN_UNDERWATER_d91a9f83
    Code { len: 31744, fnv: 0x64091e46379b2f7d, every_host: true, from: 0x7bd0, to: 0x7c00, words: &[0xD507_0077, 0x0000_562A, 0x84A9_2A29, 0x8029_FF29, 0x0100_0000, 0xBF08_2928, 0x8529_F2FF, 0x3ECC_CCCD, 0x0EEA_EA29, 0x0EEC_EC29, 0x0EEE_EE29, 0xBF82_FA54] },
    Code { len: 28992, fnv: 0x7d192e0836f775fc, every_host: true, from: 0x5df4, to: 0x5dfc, words: &[0xBF82_04C6] }, // PS_PBR_MATERIAL_SKIN_WETNESS_eeda3dd7
    Code { len: 28992, fnv: 0x7d192e0836f775fc, every_host: true, from: 0x7110, to: 0x7140, words: &[0xD507_0087, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0F09_0805, 0x0F0D_0C05, 0x0F0F_0E05, 0xBF82_FB2F] },
    Code { len: 20352, fnv: 0x4d0e7a7b58eb2120, every_host: true, from: 0x4208, to: 0x4210, words: &[0xBF82_0351] }, // PS_PBR_MATERIAL_STANDARD_42ad1e50
    Code { len: 20352, fnv: 0x4d0e7a7b58eb2120, every_host: true, from: 0x4f50, to: 0x4f80, words: &[0xD507_005A, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EA8_A811, 0x0EAC_AC11, 0x0EB4_B411, 0xBF82_FCA4] },
    Code { len: 34560, fnv: 0xe05a45d589190e1e, every_host: true, from: 0x6928, to: 0x6930, words: &[0xBF82_0769] }, // PS_PBR_MATERIAL_STANDARD_GLOBAL_GLINTS_27310b67
    Code { len: 34560, fnv: 0xe05a45d589190e1e, every_host: true, from: 0x86d0, to: 0x8700, words: &[0xD507_0074, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED6_D611, 0x0EE6_E611, 0x0EE8_E811, 0xBF82_F88C] },
    Code { len: 26560, fnv: 0x92c158a0fee62cab, every_host: true, from: 0x5388, to: 0x5390, words: &[0xBF82_0501] }, // PS_PBR_MATERIAL_STANDARD_UNDERWATER_d91a9f83
    Code { len: 26560, fnv: 0x92c158a0fee62cab, every_host: true, from: 0x6790, to: 0x67c0, words: &[0xD507_005D, 0x0000_4E26, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0EB0_B025, 0x0EB2_B225, 0x0EBA_BA25, 0xBF82_FAF4] },
    Code { len: 24064, fnv: 0xa2f5f45ce2adbbc4, every_host: true, from: 0x4d48, to: 0x4d50, words: &[0xBF82_0421] }, // PS_PBR_MATERIAL_STANDARD_WETNESS_eeda3dd7
    Code { len: 24064, fnv: 0xa2f5f45ce2adbbc4, every_host: true, from: 0x5dd0, to: 0x5e00, words: &[0xD507_006D, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED0_D011, 0x0ED8_D811, 0x0EDA_DA11, 0xBF82_FBD4] },
    Code { len: 41024, fnv: 0xc069974734bcd39e, every_host: true, from: 0x75c4, to: 0x75cc, words: &[0xBF82_0A92] }, // PS_PBR_MATERIAL_TERRAIN_GLINTS_42ad1e50
    Code { len: 41024, fnv: 0xc069974734bcd39e, every_host: true, from: 0xa010, to: 0xa040, words: &[0xD507_006C, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EDC_DC11, 0x0EDA_DA11, 0x0ED8_D811, 0xBF82_F563] },
    Code { len: 41152, fnv: 0xc937aaa4c09c1df7, every_host: true, from: 0x7664, to: 0x766c, words: &[0xBF82_0A8A] }, // PS_PBR_MATERIAL_TERRAIN_GLINTS_GLOBAL_GLINTS_27310b67
    Code { len: 41152, fnv: 0xc937aaa4c09c1df7, every_host: true, from: 0xa090, to: 0xa0c0, words: &[0xD507_006C, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EDC_DC11, 0x0EDA_DA11, 0x0ED8_D811, 0xBF82_F56B] },
    Code { len: 42240, fnv: 0x9c1f18a2ff497871, every_host: true, from: 0x79fc, to: 0x7a04, words: &[0xBF82_0AB4] }, // PS_PBR_MATERIAL_TERRAIN_GLINTS_TRANSLUCENCY_42ad1e50
    Code { len: 42240, fnv: 0x9c1f18a2ff497871, every_host: true, from: 0xa4d0, to: 0xa500, words: &[0xD507_006B, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EB4_B411, 0x0EB6_B611, 0x0ED6_D611, 0xBF82_F541] },
    Code { len: 42432, fnv: 0x78dc7c55094bee9b, every_host: true, from: 0x7a8c, to: 0x7a94, words: &[0xBF82_0AC0] }, // PS_PBR_MATERIAL_TERRAIN_GLINTS_TRANSLUCENCY_GLOBAL_GLINTS_27310b67
    Code { len: 42432, fnv: 0x78dc7c55094bee9b, every_host: true, from: 0xa590, to: 0xa5c0, words: &[0xD507_006B, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EB4_B411, 0x0EB6_B611, 0x0ED6_D611, 0xBF82_F535] },
    Code { len: 48704, fnv: 0xbd0bc797af83bed1, every_host: true, from: 0x8c14, to: 0x8c1c, words: &[0xBF82_0C7E] }, // PS_PBR_MATERIAL_TERRAIN_GLINTS_TRANSLUCENCY_UNDERWATER_d91a9f83
    Code { len: 48704, fnv: 0xbd0bc797af83bed1, every_host: true, from: 0xbe10, to: 0xbe40, words: &[0xD507_0074, 0x0000_562A, 0x84A9_2A29, 0x8029_FF29, 0x0100_0000, 0xBF08_2928, 0x8529_F2FF, 0x3ECC_CCCD, 0x0EFC_FC29, 0x0EFA_FA29, 0x0EE8_E829, 0xBF82_F377] },
    Code { len: 42752, fnv: 0xc73b201c68f07d6f, every_host: true, from: 0x7b9c, to: 0x7ba4, words: &[0xBF82_0ACC] }, // PS_PBR_MATERIAL_TERRAIN_GLINTS_TRANSLUCENCY_WETNESS_eeda3dd7
    Code { len: 42752, fnv: 0xc73b201c68f07d6f, every_host: true, from: 0xa6d0, to: 0xa700, words: &[0xD507_0076, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EF4_F411, 0x0EF2_F211, 0x0EEC_EC11, 0xBF82_F529] },
    Code { len: 47104, fnv: 0xbacee20fdde43bb1, every_host: true, from: 0x86dc, to: 0x86e4, words: &[0xBF82_0C3C] }, // PS_PBR_MATERIAL_TERRAIN_GLINTS_UNDERWATER_d91a9f83
    Code { len: 47104, fnv: 0xbacee20fdde43bb1, every_host: true, from: 0xb7d0, to: 0xb800, words: &[0xD507_005C, 0x0000_4E26, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0EB4_B425, 0x0EB6_B625, 0x0EB8_B825, 0xBF82_F3B9] },
    Code { len: 41280, fnv: 0xd70ab536454d5225, every_host: true, from: 0x76cc, to: 0x76d4, words: &[0xBF82_0A90] }, // PS_PBR_MATERIAL_TERRAIN_GLINTS_WETNESS_eeda3dd7
    Code { len: 41280, fnv: 0xd70ab536454d5225, every_host: true, from: 0xa110, to: 0xa140, words: &[0xD507_005D, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EB8_B811, 0x0EBC_BC11, 0x0EBA_BA11, 0xBF82_F565] },
    Code { len: 21632, fnv: 0xd3b5b8bdc288ebaa, every_host: true, from: 0x4640, to: 0x4648, words: &[0xBF82_0383] }, // PS_PBR_MATERIAL_TRANSLUCENCY_42ad1e50
    Code { len: 21632, fnv: 0xd3b5b8bdc288ebaa, every_host: true, from: 0x5450, to: 0x5480, words: &[0xD507_005F, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EB8_B811, 0x0EBC_BC11, 0x0EBE_BE11, 0xBF82_FC72] },
    Code { len: 35840, fnv: 0x03af72de8495ec5d, every_host: true, from: 0x6d48, to: 0x6d50, words: &[0xBF82_07A1] }, // PS_PBR_MATERIAL_TRANSLUCENCY_GLOBAL_GLINTS_27310b67
    Code { len: 35840, fnv: 0x03af72de8495ec5d, every_host: true, from: 0x8bd0, to: 0x8c00, words: &[0xD507_006F, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EB4_B411, 0x0EC6_C611, 0x0EDE_DE11, 0xBF82_F854] },
    Code { len: 27904, fnv: 0xe1e5b920576d194a, every_host: true, from: 0x5800, to: 0x5808, words: &[0xBF82_0533] }, // PS_PBR_MATERIAL_TRANSLUCENCY_UNDERWATER_d91a9f83
    Code { len: 27904, fnv: 0xe1e5b920576d194a, every_host: true, from: 0x6cd0, to: 0x6d00, words: &[0xD507_0068, 0x0000_562A, 0x84A9_2A29, 0x8029_FF29, 0x0100_0000, 0xBF08_2928, 0x8529_F2FF, 0x3ECC_CCCD, 0x0EC4_C429, 0x0ECE_CE29, 0x0ED0_D029, 0xBF82_FAC2] },
    Code { len: 25344, fnv: 0x4fb7e79d190ba555, every_host: true, from: 0x5140, to: 0x5148, words: &[0xBF82_0463] }, // PS_PBR_MATERIAL_TRANSLUCENCY_WETNESS_eeda3dd7
    Code { len: 25344, fnv: 0x4fb7e79d190ba555, every_host: true, from: 0x62d0, to: 0x6300, words: &[0xD507_0071, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EDC_DC11, 0x0EE0_E011, 0x0EE2_E211, 0xBF82_FB92] },
    // PS_CalculateExposure: its bound on brightening (the larger of s24, s25, in EV) up by its
    // span, at most half an EV (1 EV opened so far that a lit door turned to was white, and the
    // picture pumped). Out of the sun into a covered lane or garage the picture was black
    // while the title's exposure sat at that bound; without rays there is less light in the
    // shade to open on. A span of none (an exposure held, as in cutscenes) stays held, and
    // the bound on darkening is the title's, so the sun is as it was.
    Code { len: 1088, fnv: 0xe73514550bed8f45, every_host: true, from: 0x1cc, to: 0x1d4, words: &[0xBF82_0078, 0xBF80_0000] }, // s_branch to the padding
    Code { len: 1088, fnv: 0xe73514550bed8f45, every_host: true, from: 0x3b0, to: 0x3d8, words: &[0xD510_0007, 0x0000_3218, 0xD50F_0008, 0x0000_3218, 0x0812_1107, 0x1E12_12F0, 0x060E_1307, 0xD557_0006, 0x041E_1103, 0xBF82_FF7F] }, // v_max_f32 v7, s24, s25; v_min_f32 v8, s24, s25; v9 = min(v7 - v8, 1.0); v7 += v9; v_med3_f32 v6, v3, v8, v7; s_branch back
    Code { len: 1088, fnv: 0xe73514550bed8f45, every_host: true, from: 0x204, to: 0x20c, words: &[0xD557_0000, 0x041E_1100] }, // v_med3_f32 v0, v0, v8, v7
    Code { len: 1088, fnv: 0xe73514550bed8f45, every_host: true, from: 0x298, to: 0x2a0, words: &[0xD557_000A, 0x041E_1104] }, // v_med3_f32 v10, v4, v8, v7
    // CS_Sharpen, PS_Sharpen: the title's sharpening, the picture plus a multiple of
    // (4 x the pixel - its four neighbours), with no bound but 0. Where a dark figure stands
    // before a bright wall its edge pixel came out black, a line FSR then doubled: the dark
    // outline round Jason. Each channel is now held between the least and the most of the five
    // (as AMD's RCAS holds it), so a texture is as sharp and a silhouette has no ring.
    // Per channel: T = fma(c, 4, -l) - u - r - d; mn, mx of the five; out = med3(fma(s, T, c), mn, mx).
    Code { len: 576, fnv: 0xdd3edbb2d2dd42cc, every_host: true, from: 0x12c, to: 0x184, words: &[0xBF8C_C07F, 0xD54B_0005, 0x843D_ED15, 0x080A_2105, 0x080A_0105, 0x080A_0305, 0xD551_0007, 0x0402_210F, 0xD551_0007, 0x0456_0307, 0xD554_0008, 0x0402_210F, 0xD554_0008, 0x0456_0308, 0xD54B_0005, 0x0456_0A08, 0xD557_0000, 0x0422_0F05, 0xBF82_0009, 0xBF80_0000, 0xBF80_0000, 0xBF80_0000] }, // CS_Sharpen
    Code { len: 576, fnv: 0xdd3edbb2d2dd42cc, every_host: true, from: 0x19c, to: 0x228, words: &[0xD54B_0005, 0x8439_ED14, 0x080A_2505, 0x080A_1305, 0x080A_1505, 0xD551_0007, 0x0426_250E, 0xD551_0007, 0x0452_1507, 0xD554_0008, 0x0426_250E, 0xD554_0008, 0x0452_1508, 0xD54B_0005, 0x0452_0A08, 0xD557_0001, 0x0422_0F05, 0xD54B_0005, 0x8435_ED13, 0x080A_2305, 0x080A_1705, 0x080A_1905, 0xD551_0007, 0x042E_230D, 0xD551_0007, 0x044E_1907, 0xD554_0008, 0x042E_230D, 0xD554_0008, 0x044E_1908, 0xD54B_0005, 0x044E_0A08, 0xD557_0004, 0x0422_0F05, 0xBF82_FFD7] }, // CS_Sharpen
    Code { len: 512, fnv: 0xf85a8f086b5db826, every_host: true, from: 0xdc, to: 0x128, words: &[0xBF8C_3F70, 0xD54B_0010, 0x8421_ED02, 0x0820_1710, 0x0820_0B10, 0x0820_1D10, 0xD551_0011, 0x0416_1708, 0xD551_0011, 0x040A_1D11, 0xD554_0012, 0x0416_1708, 0xD554_0012, 0x040A_1D12, 0xD54B_0010, 0x040A_210F, 0xD557_0002, 0x044A_2310, 0xBF82_000B] }, // PS_Sharpen
    Code { len: 512, fnv: 0xf85a8f086b5db826, every_host: true, from: 0x154, to: 0x1e0, words: &[0xD54B_0010, 0x841D_ED01, 0x0820_1510, 0x0820_0910, 0x0820_1B10, 0xD551_0011, 0x0412_1507, 0xD551_0011, 0x0406_1B11, 0xD554_0012, 0x0412_1507, 0xD554_0012, 0x0406_1B12, 0xD54B_0010, 0x0406_210F, 0xD557_0001, 0x044A_2310, 0xD54B_0010, 0x8419_ED00, 0x0820_1310, 0x0820_0710, 0x0820_1910, 0xD551_0011, 0x040E_1306, 0xD551_0011, 0x0402_1911, 0xD554_0012, 0x040E_1306, 0xD554_0012, 0x0402_1912, 0xD54B_0010, 0x0402_210F, 0xD557_0000, 0x044A_2310, 0xBF82_FFD2] }, // PS_Sharpen
]
}
