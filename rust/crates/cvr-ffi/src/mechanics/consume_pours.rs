// Each fill is a closed surface cut inside its own vessel. Move only the
// visible chunk bit. The wall, label and closure never inherit the tilt.
#[derive(Clone, Copy)]
enum Pour {
    Inside([&'static str; 3], [u8; 3]),
    Separate([&'static str; 3]),
}
const UP_VECTORS: [V3; 50] = [
    [0.000000000, 0.000000000, 1.000000000],
    [0.453990500, 0.000000000, 0.891006524],
    [0.226995250, 0.393167306, 0.891006524],
    [-0.226995250, 0.393167306, 0.891006524],
    [-0.453990500, 0.000000000, 0.891006524],
    [-0.226995250, -0.393167306, 0.891006524],
    [0.226995250, -0.393167306, 0.891006524],
    [0.788461586, 0.256186699, 0.559192903],
    [0.487296059, 0.670705485, 0.559192903],
    [0.000000000, 0.829037573, 0.559192903],
    [-0.487296059, 0.670705485, 0.559192903],
    [-0.788461586, 0.256186699, 0.559192903],
    [-0.788461586, -0.256186699, 0.559192903],
    [-0.487296059, -0.670705485, 0.559192903],
    [0.000000000, -0.829037573, 0.559192903],
    [0.487296059, -0.670705485, 0.559192903],
    [0.788461586, -0.256186699, 0.559192903],
    [1.000000000, 0.000000000, 0.000000000],
    [0.923879533, 0.382683432, 0.000000000],
    [core::f64::consts::FRAC_1_SQRT_2, core::f64::consts::FRAC_1_SQRT_2, 0.000000000],
    [0.382683432, 0.923879533, 0.000000000],
    [0.000000000, 1.000000000, 0.000000000],
    [-0.382683432, 0.923879533, 0.000000000],
    [-core::f64::consts::FRAC_1_SQRT_2, core::f64::consts::FRAC_1_SQRT_2, 0.000000000],
    [-0.923879533, 0.382683432, 0.000000000],
    [-1.000000000, 0.000000000, 0.000000000],
    [-0.923879533, -0.382683432, 0.000000000],
    [-core::f64::consts::FRAC_1_SQRT_2, -core::f64::consts::FRAC_1_SQRT_2, 0.000000000],
    [-0.382683432, -0.923879533, 0.000000000],
    [0.000000000, -1.000000000, 0.000000000],
    [0.382683432, -0.923879533, 0.000000000],
    [core::f64::consts::FRAC_1_SQRT_2, -core::f64::consts::FRAC_1_SQRT_2, 0.000000000],
    [0.923879533, -0.382683432, 0.000000000],
    [0.788461586, 0.256186699, -0.559192903],
    [0.487296059, 0.670705485, -0.559192903],
    [0.000000000, 0.829037573, -0.559192903],
    [-0.487296059, 0.670705485, -0.559192903],
    [-0.788461586, 0.256186699, -0.559192903],
    [-0.788461586, -0.256186699, -0.559192903],
    [-0.487296059, -0.670705485, -0.559192903],
    [0.000000000, -0.829037573, -0.559192903],
    [0.487296059, -0.670705485, -0.559192903],
    [0.788461586, -0.256186699, -0.559192903],
    [0.453990500, 0.000000000, -0.891006524],
    [0.226995250, 0.393167306, -0.891006524],
    [-0.226995250, 0.393167306, -0.891006524],
    [-0.453990500, 0.000000000, -0.891006524],
    [-0.226995250, -0.393167306, -0.891006524],
    [0.226995250, -0.393167306, -0.891006524],
    [0.000000000, 0.000000000, -1.000000000],
 ];
const FILLS: u64 = (1u64 << UP_VECTORS.len()) - 1;

fn oriented_mask(mask: u64, first: u8, q: Q) -> u64 {
    let up = qrot([-q[0], -q[1], -q[2], q[3]], [0., 0., 1.]);
    let score = |a: V3| a[0]*up[0] + a[1]*up[1] + a[2]*up[2];
    let bits = (mask >> first) & FILLS;
    let old = bits.trailing_zeros() as usize;
    let mut best = 0;
    let mut weight = -2.;
    for (i, &axis) in UP_VECTORS.iter().enumerate() {
        let d = score(axis);
        if d > weight { best = i; weight = d; }
    }
    // One degree of hysteresis near a boundary avoids repeated switches
    // from small controller motions.
    if bits.is_power_of_two() && weight - score(UP_VECTORS[old]) < 0.006 {
        return mask;
    }
    (mask & !(FILLS << first)) | (1u64 << (first as usize + best))
}

// Trailerbrew has a second 50-chunk layer for grains. A single RED component has only 64 mask bits.
const MASH: [&str;3] = [
    r"betapatch\vr_cellar\grain_195_0.mesh",
    r"betapatch\vr_cellar\grain_195_1.mesh",
    r"betapatch\vr_cellar\grain_195_2.mesh",
];
fn level_liquid(h: &mut Held, q: Q) {
    // These lids hide the surface. Retain one upright fill and never animate it.
    if matches!(pose_number(h.model),75..=77|112|114|117|160) {return;}
    let j = h.bites as usize;
    if j >= 3 { return; }
    let (p, k) = match pour(h.model) {
        Some(Pour::Inside(_, first)) => (&mut h.glass, first[j]),
        Some(Pour::Separate(_)) => {
            let Some(p) = h.liquid.as_mut() else { return };
            (p, 0)
        }
        None => return,
    };
    let next = oriented_mask(p.mask, k, q);
    if p.mask != next {
        p.mask = next;
        p.dirty = true;
        if p.shown && prop_frame(p) { prop_show(p, true); }
    }
    // Follow the chosen liquid plane, including its hysteresis at sector boundaries.
    if pose_number(h.model)==195 {
        if let Some(layer)=h.liquid.as_mut() {
            let bits=(next>>k)&FILLS;
            if layer.mask!=bits {
                layer.mask=bits;
                layer.dirty=true;
                if layer.shown && prop_frame(layer) { prop_show(layer,true); }
            }
        }
    }
}
fn pour(model: &Model) -> Option<Pour> {
    Some(match pose_number(model) {
        59 => Pour::Separate([r"betapatch\vr_cellar\sealed_059_0.mesh", r"betapatch\vr_cellar\sealed_059_1.mesh", r"betapatch\vr_cellar\sealed_059_2.mesh"]),
        63 => Pour::Inside([r"betapatch\vr_cellar\sealed_063_0.mesh", r"betapatch\vr_cellar\sealed_063_1.mesh", r"betapatch\vr_cellar\sealed_063_2.mesh"], [3, 3, 3]),
        64 => Pour::Inside([r"betapatch\vr_cellar\sealed_064_0.mesh", r"betapatch\vr_cellar\sealed_064_1.mesh", r"betapatch\vr_cellar\sealed_064_2.mesh"], [6, 6, 6]),
        65 => Pour::Inside([r"betapatch\vr_cellar\sealed_065_0.mesh", r"betapatch\vr_cellar\sealed_065_1.mesh", r"betapatch\vr_cellar\sealed_065_2.mesh"], [1, 1, 1]),
        66 => Pour::Inside([r"betapatch\vr_cellar\sealed_066_0.mesh", r"betapatch\vr_cellar\sealed_066_1.mesh", r"betapatch\vr_cellar\sealed_066_2.mesh"], [2, 2, 2]),
        67 => Pour::Inside([r"betapatch\vr_cellar\sealed_067_0.mesh", r"betapatch\vr_cellar\sealed_067_1.mesh", r"betapatch\vr_cellar\sealed_067_2.mesh"], [2, 2, 2]),
        68 => Pour::Inside([r"betapatch\vr_cellar\sealed_068_0.mesh", r"betapatch\vr_cellar\sealed_068_1.mesh", r"betapatch\vr_cellar\sealed_068_2.mesh"], [2, 2, 2]),
        69 => Pour::Inside([r"betapatch\vr_cellar\sealed_069_0.mesh", r"betapatch\vr_cellar\sealed_069_1.mesh", r"betapatch\vr_cellar\sealed_069_2.mesh"], [0, 0, 0]),
        70 => Pour::Inside([r"betapatch\vr_cellar\sealed_070_0.mesh", r"betapatch\vr_cellar\sealed_070_1.mesh", r"betapatch\vr_cellar\sealed_070_2.mesh"], [1, 1, 1]),
        71 => Pour::Separate([r"betapatch\vr_cellar\sealed_071_0.mesh", r"betapatch\vr_cellar\sealed_071_1.mesh", r"betapatch\vr_cellar\sealed_071_2.mesh"]),
        72 => Pour::Separate([r"betapatch\vr_cellar\sealed_072_0.mesh", r"betapatch\vr_cellar\sealed_072_1.mesh", r"betapatch\vr_cellar\sealed_072_2.mesh"]),
        73 => Pour::Separate([r"betapatch\vr_cellar\sealed_073_0.mesh", r"betapatch\vr_cellar\sealed_073_1.mesh", r"betapatch\vr_cellar\sealed_073_2.mesh"]),
        74 => Pour::Separate([r"betapatch\vr_cellar\sealed_074_0.mesh", r"betapatch\vr_cellar\sealed_074_1.mesh", r"betapatch\vr_cellar\sealed_074_2.mesh"]),
        75 => Pour::Inside([r"betapatch\vr_cellar\sealed_075_0.mesh", r"betapatch\vr_cellar\sealed_075_0.mesh", r"betapatch\vr_cellar\sealed_075_0.mesh"], [1, 1, 1]),
        76 => Pour::Inside([r"betapatch\vr_cellar\sealed_076_0.mesh", r"betapatch\vr_cellar\sealed_076_0.mesh", r"betapatch\vr_cellar\sealed_076_0.mesh"], [1, 1, 1]),
        77 => Pour::Inside([r"betapatch\vr_cellar\sealed_077_0.mesh", r"betapatch\vr_cellar\sealed_077_0.mesh", r"betapatch\vr_cellar\sealed_077_0.mesh"], [1, 1, 1]),
        78 => Pour::Inside([r"betapatch\vr_cellar\sealed_078_0.mesh", r"betapatch\vr_cellar\sealed_078_1.mesh", r"betapatch\vr_cellar\sealed_078_2.mesh"], [1, 1, 1]),
        79 => Pour::Inside([r"betapatch\vr_cellar\sealed_079_0.mesh", r"betapatch\vr_cellar\sealed_079_1.mesh", r"betapatch\vr_cellar\sealed_079_2.mesh"], [1, 1, 1]),
        85 => Pour::Separate([r"betapatch\vr_cellar\sealed_085_0.mesh", r"betapatch\vr_cellar\sealed_085_1.mesh", r"betapatch\vr_cellar\sealed_085_2.mesh"]),
        92 => Pour::Separate([r"betapatch\vr_cellar\sealed_092_0.mesh", r"betapatch\vr_cellar\sealed_092_1.mesh", r"betapatch\vr_cellar\sealed_092_2.mesh"]),
        97 => Pour::Inside([r"betapatch\vr_cellar\sealed_097_0.mesh", r"betapatch\vr_cellar\sealed_097_1.mesh", r"betapatch\vr_cellar\sealed_097_2.mesh"], [2, 0, 0]),
        100 => Pour::Separate([r"betapatch\vr_cellar\sealed_100_0.mesh", r"betapatch\vr_cellar\sealed_100_1.mesh", r"betapatch\vr_cellar\sealed_100_2.mesh"]),
        102 => Pour::Inside([r"betapatch\vr_cellar\sealed_102_0.mesh", r"betapatch\vr_cellar\sealed_102_1.mesh", r"betapatch\vr_cellar\sealed_102_2.mesh"], [2, 2, 2]),
        103 => Pour::Separate([r"betapatch\vr_cellar\sealed_103_0.mesh", r"betapatch\vr_cellar\sealed_103_1.mesh", r"betapatch\vr_cellar\sealed_103_2.mesh"]),
        104 => Pour::Separate([r"betapatch\vr_cellar\sealed_104_0.mesh", r"betapatch\vr_cellar\sealed_104_1.mesh", r"betapatch\vr_cellar\sealed_104_2.mesh"]),
        105 => Pour::Inside([r"betapatch\vr_cellar\sealed_105_0.mesh", r"betapatch\vr_cellar\sealed_105_1.mesh", r"betapatch\vr_cellar\sealed_105_2.mesh"], [2, 2, 2]),
        106 => Pour::Inside([r"betapatch\vr_cellar\sealed_106_0.mesh", r"betapatch\vr_cellar\sealed_106_1.mesh", r"betapatch\vr_cellar\sealed_106_2.mesh"], [2, 2, 2]),
        107 => Pour::Inside([r"betapatch\vr_cellar\sealed_107_0.mesh", r"betapatch\vr_cellar\sealed_107_1.mesh", r"betapatch\vr_cellar\sealed_107_2.mesh"], [2, 2, 2]),
        108 => Pour::Inside([r"betapatch\vr_cellar\sealed_108_0.mesh", r"betapatch\vr_cellar\sealed_108_1.mesh", r"betapatch\vr_cellar\sealed_108_2.mesh"], [1, 1, 1]),
        109 => Pour::Inside([r"betapatch\vr_cellar\sealed_109_0.mesh", r"betapatch\vr_cellar\sealed_109_1.mesh", r"betapatch\vr_cellar\sealed_109_2.mesh"], [1, 1, 1]),
        110 => Pour::Separate([r"betapatch\vr_cellar\sealed_110_0.mesh", r"betapatch\vr_cellar\sealed_110_1.mesh", r"betapatch\vr_cellar\sealed_110_2.mesh"]),
        111 => Pour::Inside([r"betapatch\vr_cellar\sealed_111_0.mesh", r"betapatch\vr_cellar\sealed_111_1.mesh", r"betapatch\vr_cellar\sealed_111_2.mesh"], [4, 4, 4]),
        112 => Pour::Inside([r"betapatch\vr_cellar\sealed_112_0.mesh", r"betapatch\vr_cellar\sealed_112_0.mesh", r"betapatch\vr_cellar\sealed_112_0.mesh"], [1, 1, 1]),
        113 => Pour::Separate([r"betapatch\vr_cellar\sealed_113_0.mesh", r"betapatch\vr_cellar\sealed_113_1.mesh", r"betapatch\vr_cellar\sealed_113_2.mesh"]),
        114 => Pour::Inside([r"betapatch\vr_cellar\sealed_114_0.mesh", r"betapatch\vr_cellar\sealed_114_0.mesh", r"betapatch\vr_cellar\sealed_114_0.mesh"], [1, 1, 1]),
        115 => Pour::Inside([r"betapatch\vr_cellar\sealed_115_0.mesh", r"betapatch\vr_cellar\sealed_115_1.mesh", r"betapatch\vr_cellar\sealed_115_2.mesh"], [1, 1, 1]),
        116 => Pour::Inside([r"betapatch\vr_cellar\sealed_116_0.mesh", r"betapatch\vr_cellar\sealed_116_1.mesh", r"betapatch\vr_cellar\sealed_116_2.mesh"], [1, 1, 1]),
        117 => Pour::Inside([r"betapatch\vr_cellar\sealed_117_0.mesh", r"betapatch\vr_cellar\sealed_117_0.mesh", r"betapatch\vr_cellar\sealed_117_0.mesh"], [1, 1, 1]),
        118 => Pour::Separate([r"betapatch\vr_cellar\sealed_118_0.mesh", r"betapatch\vr_cellar\sealed_118_1.mesh", r"betapatch\vr_cellar\sealed_118_2.mesh"]),
        119 => Pour::Separate([r"betapatch\vr_cellar\sealed_119_0.mesh", r"betapatch\vr_cellar\sealed_119_1.mesh", r"betapatch\vr_cellar\sealed_119_2.mesh"]),
        120 => Pour::Separate([r"betapatch\vr_cellar\sealed_120_0.mesh", r"betapatch\vr_cellar\sealed_120_1.mesh", r"betapatch\vr_cellar\sealed_120_2.mesh"]),
        121 => Pour::Separate([r"betapatch\vr_cellar\sealed_121_0.mesh", r"betapatch\vr_cellar\sealed_121_1.mesh", r"betapatch\vr_cellar\sealed_121_2.mesh"]),
        122 => Pour::Separate([r"betapatch\vr_cellar\sealed_122_0.mesh", r"betapatch\vr_cellar\sealed_122_1.mesh", r"betapatch\vr_cellar\sealed_122_2.mesh"]),
        123 => Pour::Separate([r"betapatch\vr_cellar\sealed_123_0.mesh", r"betapatch\vr_cellar\sealed_123_1.mesh", r"betapatch\vr_cellar\sealed_123_2.mesh"]),
        124 => Pour::Separate([r"betapatch\vr_cellar\sealed_124_0.mesh", r"betapatch\vr_cellar\sealed_124_1.mesh", r"betapatch\vr_cellar\sealed_124_2.mesh"]),
        128 => Pour::Separate([r"betapatch\vr_cellar\sealed_128_0.mesh", r"betapatch\vr_cellar\sealed_128_1.mesh", r"betapatch\vr_cellar\sealed_128_2.mesh"]),
        129 => Pour::Separate([r"betapatch\vr_cellar\sealed_129_0.mesh", r"betapatch\vr_cellar\sealed_129_1.mesh", r"betapatch\vr_cellar\sealed_129_2.mesh"]),
        130 => Pour::Separate([r"betapatch\vr_cellar\sealed_130_0.mesh", r"betapatch\vr_cellar\sealed_130_1.mesh", r"betapatch\vr_cellar\sealed_130_2.mesh"]),
        131 => Pour::Separate([r"betapatch\vr_cellar\sealed_131_0.mesh", r"betapatch\vr_cellar\sealed_131_1.mesh", r"betapatch\vr_cellar\sealed_131_2.mesh"]),
        132 => Pour::Separate([r"betapatch\vr_cellar\sealed_132_0.mesh", r"betapatch\vr_cellar\sealed_132_1.mesh", r"betapatch\vr_cellar\sealed_132_2.mesh"]),
        148 => Pour::Separate([r"betapatch\vr_cellar\sealed_148_0.mesh", r"betapatch\vr_cellar\sealed_148_1.mesh", r"betapatch\vr_cellar\sealed_148_2.mesh"]),
        151 => Pour::Inside([r"betapatch\vr_cellar\sealed_151_0.mesh", r"betapatch\vr_cellar\sealed_151_1.mesh", r"betapatch\vr_cellar\sealed_151_2.mesh"], [2, 2, 2]),
        152 => Pour::Inside([r"betapatch\vr_cellar\sealed_152_0.mesh", r"betapatch\vr_cellar\sealed_152_1.mesh", r"betapatch\vr_cellar\sealed_152_2.mesh"], [3, 3, 3]),
        153 => Pour::Inside([r"betapatch\vr_cellar\sealed_153_0.mesh", r"betapatch\vr_cellar\sealed_153_1.mesh", r"betapatch\vr_cellar\sealed_153_2.mesh"], [2, 2, 2]),
        154 => Pour::Inside([r"betapatch\vr_cellar\sealed_154_0.mesh", r"betapatch\vr_cellar\sealed_154_1.mesh", r"betapatch\vr_cellar\sealed_154_2.mesh"], [1, 1, 1]),
        155 => Pour::Inside([r"betapatch\vr_cellar\sealed_155_0.mesh", r"betapatch\vr_cellar\sealed_155_1.mesh", r"betapatch\vr_cellar\sealed_155_2.mesh"], [2, 2, 2]),
        156 => Pour::Inside([r"betapatch\vr_cellar\sealed_156_0.mesh", r"betapatch\vr_cellar\sealed_156_1.mesh", r"betapatch\vr_cellar\sealed_156_2.mesh"], [2, 2, 2]),
        157 => Pour::Inside([r"betapatch\vr_cellar\sealed_157_0.mesh", r"betapatch\vr_cellar\sealed_157_1.mesh", r"betapatch\vr_cellar\sealed_157_2.mesh"], [3, 3, 3]),
        158 => Pour::Separate([r"betapatch\vr_cellar\sealed_158_0.mesh", r"betapatch\vr_cellar\sealed_158_1.mesh", r"betapatch\vr_cellar\sealed_158_2.mesh"]),
        159 => Pour::Separate([r"betapatch\vr_cellar\sealed_159_0.mesh", r"betapatch\vr_cellar\sealed_159_1.mesh", r"betapatch\vr_cellar\sealed_159_2.mesh"]),
        160 => Pour::Inside([r"betapatch\vr_cellar\sealed_160_0.mesh", r"betapatch\vr_cellar\sealed_160_0.mesh", r"betapatch\vr_cellar\sealed_160_0.mesh"], [0, 0, 0]),
        161 => Pour::Separate([r"betapatch\vr_cellar\sealed_161_0.mesh", r"betapatch\vr_cellar\sealed_161_1.mesh", r"betapatch\vr_cellar\sealed_161_2.mesh"]),
        162 => Pour::Separate([r"betapatch\vr_cellar\sealed_162_0.mesh", r"betapatch\vr_cellar\sealed_162_1.mesh", r"betapatch\vr_cellar\sealed_162_2.mesh"]),
        163 => Pour::Separate([r"betapatch\vr_cellar\sealed_163_0.mesh", r"betapatch\vr_cellar\sealed_163_1.mesh", r"betapatch\vr_cellar\sealed_163_2.mesh"]),
        164 => Pour::Separate([r"betapatch\vr_cellar\sealed_164_0.mesh", r"betapatch\vr_cellar\sealed_164_1.mesh", r"betapatch\vr_cellar\sealed_164_2.mesh"]),
        165 => Pour::Separate([r"betapatch\vr_cellar\sealed_165_0.mesh", r"betapatch\vr_cellar\sealed_165_1.mesh", r"betapatch\vr_cellar\sealed_165_2.mesh"]),
        166 => Pour::Separate([r"betapatch\vr_cellar\sealed_166_0.mesh", r"betapatch\vr_cellar\sealed_166_1.mesh", r"betapatch\vr_cellar\sealed_166_2.mesh"]),
        167 => Pour::Separate([r"betapatch\vr_cellar\sealed_167_0.mesh", r"betapatch\vr_cellar\sealed_167_1.mesh", r"betapatch\vr_cellar\sealed_167_2.mesh"]),
        168 => Pour::Separate([r"betapatch\vr_cellar\sealed_168_0.mesh", r"betapatch\vr_cellar\sealed_168_1.mesh", r"betapatch\vr_cellar\sealed_168_2.mesh"]),
        169 => Pour::Separate([r"betapatch\vr_cellar\sealed_169_0.mesh", r"betapatch\vr_cellar\sealed_169_1.mesh", r"betapatch\vr_cellar\sealed_169_2.mesh"]),
        170 => Pour::Separate([r"betapatch\vr_cellar\sealed_170_0.mesh", r"betapatch\vr_cellar\sealed_170_1.mesh", r"betapatch\vr_cellar\sealed_170_2.mesh"]),
        171 => Pour::Separate([r"betapatch\vr_cellar\sealed_171_0.mesh", r"betapatch\vr_cellar\sealed_171_1.mesh", r"betapatch\vr_cellar\sealed_171_2.mesh"]),
        172 => Pour::Separate([r"betapatch\vr_cellar\sealed_172_0.mesh", r"betapatch\vr_cellar\sealed_172_1.mesh", r"betapatch\vr_cellar\sealed_172_2.mesh"]),
        183 => Pour::Separate([r"betapatch\vr_cellar\sealed_183_0.mesh", r"betapatch\vr_cellar\sealed_183_1.mesh", r"betapatch\vr_cellar\sealed_183_2.mesh"]),
        187 => Pour::Separate([r"betapatch\vr_cellar\sealed_187_0.mesh", r"betapatch\vr_cellar\sealed_187_1.mesh", r"betapatch\vr_cellar\sealed_187_2.mesh"]),
        188 => Pour::Separate([r"betapatch\vr_cellar\sealed_188_0.mesh", r"betapatch\vr_cellar\sealed_188_1.mesh", r"betapatch\vr_cellar\sealed_188_2.mesh"]),
        192 => Pour::Separate([r"betapatch\vr_cellar\sealed_192_0.mesh", r"betapatch\vr_cellar\sealed_192_1.mesh", r"betapatch\vr_cellar\sealed_192_2.mesh"]),
        194 => Pour::Inside([r"betapatch\vr_cellar\sealed_194_0.mesh", r"betapatch\vr_cellar\sealed_194_1.mesh", r"betapatch\vr_cellar\sealed_194_2.mesh"], [2, 2, 2]),
        195 => Pour::Inside([r"betapatch\vr_cellar\sealed_195_0.mesh", r"betapatch\vr_cellar\sealed_195_1.mesh", r"betapatch\vr_cellar\sealed_195_2.mesh"], [1, 1, 1]),
        196 => Pour::Inside([r"betapatch\vr_cellar\sealed_196_0.mesh", r"betapatch\vr_cellar\sealed_196_1.mesh", r"betapatch\vr_cellar\sealed_196_2.mesh"], [0, 0, 0]),
        197 => Pour::Separate([r"betapatch\vr_cellar\sealed_197_0.mesh", r"betapatch\vr_cellar\sealed_197_1.mesh", r"betapatch\vr_cellar\sealed_197_2.mesh"]),
        198 => Pour::Separate([r"betapatch\vr_cellar\sealed_198_0.mesh", r"betapatch\vr_cellar\sealed_198_1.mesh", r"betapatch\vr_cellar\sealed_198_2.mesh"]),
        204 => Pour::Inside([r"betapatch\vr_cellar\sealed_204_0.mesh", r"betapatch\vr_cellar\sealed_204_1.mesh", r"betapatch\vr_cellar\sealed_204_2.mesh"], [1, 1, 1]),
        207 => Pour::Inside([r"betapatch\vr_cellar\sealed_207_0.mesh", r"betapatch\vr_cellar\sealed_207_1.mesh", r"betapatch\vr_cellar\sealed_207_2.mesh"], [1, 1, 1]),
        208 => Pour::Inside([r"betapatch\vr_cellar\sealed_208_0.mesh", r"betapatch\vr_cellar\sealed_208_1.mesh", r"betapatch\vr_cellar\sealed_208_2.mesh"], [1, 1, 1]),
        209 => Pour::Inside([r"betapatch\vr_cellar\sealed_209_0.mesh", r"betapatch\vr_cellar\sealed_209_1.mesh", r"betapatch\vr_cellar\sealed_209_2.mesh"], [2, 2, 2]),
        210 => Pour::Inside([r"betapatch\vr_cellar\sealed_210_0.mesh", r"betapatch\vr_cellar\sealed_210_1.mesh", r"betapatch\vr_cellar\sealed_210_2.mesh"], [1, 1, 1]),
        211 => Pour::Inside([r"betapatch\vr_cellar\sealed_211_0.mesh", r"betapatch\vr_cellar\sealed_211_1.mesh", r"betapatch\vr_cellar\sealed_211_2.mesh"], [1, 1, 1]),
        212 => Pour::Inside([r"betapatch\vr_cellar\sealed_212_0.mesh", r"betapatch\vr_cellar\sealed_212_1.mesh", r"betapatch\vr_cellar\sealed_212_2.mesh"], [3, 3, 3]),
        213 => Pour::Inside([r"betapatch\vr_cellar\sealed_213_0.mesh", r"betapatch\vr_cellar\sealed_213_1.mesh", r"betapatch\vr_cellar\sealed_213_2.mesh"], [1, 1, 1]),
        214 => Pour::Inside([r"betapatch\vr_cellar\sealed_214_0.mesh", r"betapatch\vr_cellar\sealed_214_1.mesh", r"betapatch\vr_cellar\sealed_214_2.mesh"], [1, 1, 1]),
        215 => Pour::Inside([r"betapatch\vr_cellar\sealed_215_0.mesh", r"betapatch\vr_cellar\sealed_215_1.mesh", r"betapatch\vr_cellar\sealed_215_2.mesh"], [1, 1, 1]),
        216 => Pour::Inside([r"betapatch\vr_cellar\sealed_216_0.mesh", r"betapatch\vr_cellar\sealed_216_1.mesh", r"betapatch\vr_cellar\sealed_216_2.mesh"], [1, 1, 1]),
        222 => Pour::Separate([r"betapatch\vr_cellar\sealed_222_0.mesh", r"betapatch\vr_cellar\sealed_222_1.mesh", r"betapatch\vr_cellar\sealed_222_2.mesh"]),
        400 => Pour::Separate([r"betapatch\vr_cellar\sealed_400_0.mesh", r"betapatch\vr_cellar\sealed_400_1.mesh", r"betapatch\vr_cellar\sealed_400_2.mesh"]),
        401 => Pour::Separate([r"betapatch\vr_cellar\sealed_401_0.mesh", r"betapatch\vr_cellar\sealed_401_1.mesh", r"betapatch\vr_cellar\sealed_401_2.mesh"]),
        405 => Pour::Separate([r"betapatch\vr_cellar\sealed_405_0.mesh", r"betapatch\vr_cellar\sealed_405_1.mesh", r"betapatch\vr_cellar\sealed_405_2.mesh"]),
        406 => Pour::Separate([r"betapatch\vr_cellar\sealed_406_0.mesh", r"betapatch\vr_cellar\sealed_406_1.mesh", r"betapatch\vr_cellar\sealed_406_2.mesh"]),
        407 => Pour::Separate([r"betapatch\vr_cellar\sealed_407_0.mesh", r"betapatch\vr_cellar\sealed_407_1.mesh", r"betapatch\vr_cellar\sealed_407_2.mesh"]),
        408 => Pour::Separate([r"betapatch\vr_cellar\sealed_408_0.mesh", r"betapatch\vr_cellar\sealed_408_1.mesh", r"betapatch\vr_cellar\sealed_408_2.mesh"]),
        409 => Pour::Separate([r"betapatch\vr_cellar\sealed_409_0.mesh", r"betapatch\vr_cellar\sealed_409_1.mesh", r"betapatch\vr_cellar\sealed_409_2.mesh"]),
        410 => Pour::Separate([r"betapatch\vr_cellar\sealed_410_0.mesh", r"betapatch\vr_cellar\sealed_410_1.mesh", r"betapatch\vr_cellar\sealed_410_2.mesh"]),
        411 => Pour::Separate([r"betapatch\vr_cellar\sealed_411_0.mesh", r"betapatch\vr_cellar\sealed_411_1.mesh", r"betapatch\vr_cellar\sealed_411_2.mesh"]),
        412 => Pour::Separate([r"betapatch\vr_cellar\sealed_412_0.mesh", r"betapatch\vr_cellar\sealed_412_1.mesh", r"betapatch\vr_cellar\sealed_412_2.mesh"]),
        413 => Pour::Separate([r"betapatch\vr_cellar\sealed_413_0.mesh", r"betapatch\vr_cellar\sealed_413_1.mesh", r"betapatch\vr_cellar\sealed_413_2.mesh"]),
        414 => Pour::Separate([r"betapatch\vr_cellar\sealed_414_0.mesh", r"betapatch\vr_cellar\sealed_414_1.mesh", r"betapatch\vr_cellar\sealed_414_2.mesh"]),
        428 => Pour::Separate([r"betapatch\vr_cellar\sealed_428_0.mesh", r"betapatch\vr_cellar\sealed_428_1.mesh", r"betapatch\vr_cellar\sealed_428_2.mesh"]),
        429 => Pour::Separate([r"betapatch\vr_cellar\sealed_429_0.mesh", r"betapatch\vr_cellar\sealed_429_1.mesh", r"betapatch\vr_cellar\sealed_429_2.mesh"]),
        430 => Pour::Separate([r"betapatch\vr_cellar\sealed_430_0.mesh", r"betapatch\vr_cellar\sealed_430_1.mesh", r"betapatch\vr_cellar\sealed_430_2.mesh"]),
        431 => Pour::Separate([r"betapatch\vr_cellar\sealed_431_0.mesh", r"betapatch\vr_cellar\sealed_431_1.mesh", r"betapatch\vr_cellar\sealed_431_2.mesh"]),
        432 => Pour::Separate([r"betapatch\vr_cellar\sealed_432_0.mesh", r"betapatch\vr_cellar\sealed_432_1.mesh", r"betapatch\vr_cellar\sealed_432_2.mesh"]),
        433 => Pour::Separate([r"betapatch\vr_cellar\sealed_433_0.mesh", r"betapatch\vr_cellar\sealed_433_1.mesh", r"betapatch\vr_cellar\sealed_433_2.mesh"]),
        434 => Pour::Separate([r"betapatch\vr_cellar\sealed_434_0.mesh", r"betapatch\vr_cellar\sealed_434_1.mesh", r"betapatch\vr_cellar\sealed_434_2.mesh"]),
        440 => Pour::Separate([r"betapatch\vr_cellar\sealed_440_0.mesh", r"betapatch\vr_cellar\sealed_440_1.mesh", r"betapatch\vr_cellar\sealed_440_2.mesh"]),
        441 => Pour::Separate([r"betapatch\vr_cellar\sealed_441_0.mesh", r"betapatch\vr_cellar\sealed_441_1.mesh", r"betapatch\vr_cellar\sealed_441_2.mesh"]),
        442 => Pour::Separate([r"betapatch\vr_cellar\sealed_442_0.mesh", r"betapatch\vr_cellar\sealed_442_1.mesh", r"betapatch\vr_cellar\sealed_442_2.mesh"]),
        457 => Pour::Separate([r"betapatch\vr_cellar\sealed_457_0.mesh", r"betapatch\vr_cellar\sealed_457_1.mesh", r"betapatch\vr_cellar\sealed_457_2.mesh"]),
        611 => Pour::Separate([r"betapatch\vr_cellar\sealed_611_0.mesh", r"betapatch\vr_cellar\sealed_611_1.mesh", r"betapatch\vr_cellar\sealed_611_2.mesh"]),
        612 => Pour::Separate([r"betapatch\vr_cellar\sealed_612_0.mesh", r"betapatch\vr_cellar\sealed_612_1.mesh", r"betapatch\vr_cellar\sealed_612_2.mesh"]),
        613 => Pour::Separate([r"betapatch\vr_cellar\sealed_613_0.mesh", r"betapatch\vr_cellar\sealed_613_1.mesh", r"betapatch\vr_cellar\sealed_613_2.mesh"]),
        614 => Pour::Separate([r"betapatch\vr_cellar\sealed_614_0.mesh", r"betapatch\vr_cellar\sealed_614_1.mesh", r"betapatch\vr_cellar\sealed_614_2.mesh"]),
        615 => Pour::Separate([r"betapatch\vr_cellar\sealed_615_0.mesh", r"betapatch\vr_cellar\sealed_615_1.mesh", r"betapatch\vr_cellar\sealed_615_2.mesh"]),
        616 => Pour::Separate([r"betapatch\vr_cellar\sealed_616_0.mesh", r"betapatch\vr_cellar\sealed_616_1.mesh", r"betapatch\vr_cellar\sealed_616_2.mesh"]),
        617 => Pour::Separate([r"betapatch\vr_cellar\sealed_617_0.mesh", r"betapatch\vr_cellar\sealed_617_1.mesh", r"betapatch\vr_cellar\sealed_617_2.mesh"]),
        618 => Pour::Separate([r"betapatch\vr_cellar\sealed_618_0.mesh", r"betapatch\vr_cellar\sealed_618_1.mesh", r"betapatch\vr_cellar\sealed_618_2.mesh"]),
        619 => Pour::Separate([r"betapatch\vr_cellar\sealed_619_0.mesh", r"betapatch\vr_cellar\sealed_619_1.mesh", r"betapatch\vr_cellar\sealed_619_2.mesh"]),
        620 => Pour::Separate([r"betapatch\vr_cellar\sealed_620_0.mesh", r"betapatch\vr_cellar\sealed_620_1.mesh", r"betapatch\vr_cellar\sealed_620_2.mesh"]),
        621 => Pour::Separate([r"betapatch\vr_cellar\sealed_621_0.mesh", r"betapatch\vr_cellar\sealed_621_1.mesh", r"betapatch\vr_cellar\sealed_621_2.mesh"]),
        622 => Pour::Separate([r"betapatch\vr_cellar\sealed_622_0.mesh", r"betapatch\vr_cellar\sealed_622_1.mesh", r"betapatch\vr_cellar\sealed_622_2.mesh"]),
        623 => Pour::Separate([r"betapatch\vr_cellar\sealed_623_0.mesh", r"betapatch\vr_cellar\sealed_623_1.mesh", r"betapatch\vr_cellar\sealed_623_2.mesh"]),
        624 => Pour::Separate([r"betapatch\vr_cellar\sealed_624_0.mesh", r"betapatch\vr_cellar\sealed_624_1.mesh", r"betapatch\vr_cellar\sealed_624_2.mesh"]),
        _ => return None,
    })
}
// Scene glass appearances contain their own displaced surface. Hide it at
// every stage, including the empty cup. Keep the shell, stem and garnish.
fn scene_surface(model: &Model) -> u64 {
    match pose_number(model) {
        611..=623 => 4,
        624 => 2,
        _ => 0,
    }
}
