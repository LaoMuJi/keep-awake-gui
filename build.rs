use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR missing"));
    let ico_path = out_dir.join("app.ico");
    let rc_path = out_dir.join("app.rc");
    let res_path = out_dir.join("app.res");

    // 轻量多尺寸图标（适配托盘 16/24/32 与窗口/任务栏 32/48）
    let sizes = [16u32, 24, 32, 48];
    let ico_bytes = build_ico(&sizes);
    fs::write(&ico_path, ico_bytes).expect("failed to write app.ico");
    fs::write(&rc_path, "1 ICON \"app.ico\"\r\n").expect("failed to write app.rc");

    let rc_exe = find_rc_exe().expect("Windows SDK rc.exe not found");
    let status = Command::new(&rc_exe)
        .current_dir(&out_dir)
        .args(["/nologo", "/fo", "app.res", "app.rc"])
        .status()
        .expect("failed to execute rc.exe");
    assert!(status.success(), "rc.exe failed with status: {status}");

    println!("cargo:rustc-link-arg-bins={}", res_path.display());
}

fn find_rc_exe() -> Option<PathBuf> {
    if let Some(paths) = env::var_os("PATH") {
        for dir in env::split_paths(&paths) {
            let candidate = dir.join("rc.exe");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }

    let mut roots: Vec<PathBuf> = Vec::new();
    if let Ok(sdk) = env::var("WindowsSdkDir") {
        roots.push(PathBuf::from(sdk).join("bin"));
    }
    if let Ok(pf86) = env::var("ProgramFiles(x86)") {
        roots.push(PathBuf::from(pf86).join("Windows Kits").join("10").join("bin"));
    }
    roots.push(PathBuf::from(r"C:\Program Files (x86)\Windows Kits\10\bin"));

    let mut candidates: Vec<(Vec<u32>, PathBuf)> = Vec::new();
    for root in roots {
        if let Ok(entries) = fs::read_dir(&root) {
            for entry in entries.flatten() {
                let path = entry.path();
                if !path.is_dir() {
                    continue;
                }
                let name = entry.file_name().to_string_lossy().to_string();
                let ver: Vec<u32> = name
                    .split('.')
                    .filter_map(|p| p.parse::<u32>().ok())
                    .collect();
                if ver.is_empty() {
                    continue;
                }
                for arch in ["x64", "x86"] {
                    let rc = path.join(arch).join("rc.exe");
                    if rc.is_file() {
                        candidates.push((ver.clone(), rc));
                        break;
                    }
                }
            }
        }
    }

    candidates.sort_by(|a, b| b.0.cmp(&a.0));
    candidates.into_iter().next().map(|(_, p)| p)
}

fn build_ico(sizes: &[u32]) -> Vec<u8> {
    let images: Vec<Vec<u8>> = sizes.iter().map(|&s| render_ico_image(s)).collect();

    let count = sizes.len() as u16;
    let mut out = Vec::new();
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());

    let mut offset = 6u32 + (sizes.len() as u32) * 16;
    for (&s, img) in sizes.iter().zip(images.iter()) {
        let dim = if s >= 256 { 0u8 } else { s as u8 };
        out.push(dim);
        out.push(dim);
        out.push(0);
        out.push(0);
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&32u16.to_le_bytes());
        out.extend_from_slice(&(img.len() as u32).to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset += img.len() as u32;
    }

    for img in images {
        out.extend_from_slice(&img);
    }
    out
}

fn render_ico_image(size: u32) -> Vec<u8> {
    let samples = if size <= 32 { 4u32 } else { 2u32 };
    let aa = 1.0 / (size as f32);
    let xor_len = (size * size * 4) as usize;
    let and_stride = (((size as usize) + 31) / 32) * 4;
    let and_len = and_stride * (size as usize);

    let mut out = Vec::with_capacity(40 + xor_len + and_len);
    // BITMAPINFOHEADER
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(size as i32).to_le_bytes());
    out.extend_from_slice(&((size * 2) as i32).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&((xor_len + and_len) as u32).to_le_bytes());
    out.extend_from_slice(&0i32.to_le_bytes());
    out.extend_from_slice(&0i32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());

    let mut alphas = vec![0u8; (size * size) as usize];
    let n = (samples * samples) as f32;
    let to_u8 = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;

    // Bottom-to-top pixel rows
    for row in (0..size).rev() {
        for col in 0..size {
            let mut acc = [0.0f32; 4];
            for sy in 0..samples {
                for sx in 0..samples {
                    let px = (col as f32 + (sx as f32 + 0.5) / samples as f32) / size as f32;
                    let py = (row as f32 + (sy as f32 + 0.5) / samples as f32) / size as f32;
                    let c = sample_icon(px, py, aa);
                    let sa = c[3];
                    acc[0] += c[0] * sa;
                    acc[1] += c[1] * sa;
                    acc[2] += c[2] * sa;
                    acc[3] += sa;
                }
            }

            let a = (acc[3] / n).clamp(0.0, 1.0);
            let (r, g, b) = if acc[3] > 1e-6 {
                (acc[0] / acc[3], acc[1] / acc[3], acc[2] / acc[3])
            } else {
                (0.0, 0.0, 0.0)
            };

            let a_u8 = to_u8(a);
            alphas[(row * size + col) as usize] = a_u8;
            out.push(to_u8(b));
            out.push(to_u8(g));
            out.push(to_u8(r));
            out.push(a_u8);
        }
    }

    // AND mask (bottom-to-top, 1 = transparent)
    let mut and_row = vec![0u8; and_stride];
    for row in (0..size).rev() {
        and_row.fill(0);
        for col in 0..size {
            if alphas[(row * size + col) as usize] < 16 {
                let byte_idx = (col / 8) as usize;
                let bit = 7 - (col % 8);
                and_row[byte_idx] |= 1u8 << bit;
            }
        }
        out.extend_from_slice(&and_row);
    }

    out
}

fn cov(dist: f32, aa: f32) -> f32 {
    (0.5 - dist / aa).clamp(0.0, 1.0)
}

fn blend_over(dst: [f32; 4], src: [f32; 4]) -> [f32; 4] {
    let sa = src[3].clamp(0.0, 1.0);
    let da = dst[3].clamp(0.0, 1.0);
    let out_a = sa + da * (1.0 - sa);
    if out_a <= 1e-6 {
        return [0.0; 4];
    }
    [
        (src[0] * sa + dst[0] * da * (1.0 - sa)) / out_a,
        (src[1] * sa + dst[1] * da * (1.0 - sa)) / out_a,
        (src[2] * sa + dst[2] * da * (1.0 - sa)) / out_a,
        out_a,
    ]
}

fn sd_round_box(px: f32, py: f32, cx: f32, cy: f32, hx: f32, hy: f32, r: f32) -> f32 {
    let qx = (px - cx).abs() - hx + r;
    let qy = (py - cy).abs() - hy + r;
    (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) - r
}

fn sd_segment(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let pax = px - ax;
    let pay = py - ay;
    let bax = bx - ax;
    let bay = by - ay;
    let denom = bax * bax + bay * bay;
    let h = if denom > 1e-10 {
        ((pax * bax + pay * bay) / denom).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let dx = pax - bax * h;
    let dy = pay - bay * h;
    (dx * dx + dy * dy).sqrt()
}

fn sd_power_arc(px: f32, py: f32, cx: f32, cy: f32, radius: f32, gap_half_rad: f32) -> f32 {
    let dx = (px - cx).abs();
    let dy = py - cy;
    let ang_from_top = dx.atan2(-dy);
    if ang_from_top >= gap_half_rad {
        ((dx * dx + dy * dy).sqrt() - radius).abs()
    } else {
        let ex = radius * gap_half_rad.sin();
        let ey = -radius * gap_half_rad.cos();
        let ddx = dx - ex;
        let ddy = dy - ey;
        (ddx * ddx + ddy * ddy).sqrt()
    }
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn sample_icon(px: f32, py: f32, aa: f32) -> [f32; 4] {
    // 1. 深石板蓝圆角徽章底板（浅色/深色任务栏均高对比度）
    let d_badge = sd_round_box(px, py, 0.50, 0.50, 0.45, 0.45, 0.22);
    let badge_a = cov(d_badge, aa);
    if badge_a <= 0.0 {
        return [0.0; 4];
    }

    let bg_t = ((py - 0.05) / 0.90).clamp(0.0, 1.0);
    let mut col = [
        mix(0.11, 0.06, bg_t),
        mix(0.16, 0.09, bg_t),
        mix(0.24, 0.15, bg_t),
        badge_a,
    ];

    // 清晰内描边，保证深色托盘中轮廓分明
    let rim_d = (d_badge + 0.016).abs() - 0.010;
    col = blend_over(col, [0.58, 0.88, 0.96, cov(rim_d, aa) * 0.24]);

    // 2. 经典高辨识度电源符号（⏻）：小尺寸托盘下依然锐利清晰
    let stroke_half = 0.056;
    let d_arc = sd_power_arc(px, py, 0.50, 0.54, 0.255, 0.80) - stroke_half;
    let d_stem = sd_segment(px, py, 0.50, 0.21, 0.50, 0.48) - stroke_half;
    let d_sym = d_arc.min(d_stem);

    // 柔和青绿微光
    if d_sym < 0.09 {
        let glow = (1.0 - (d_sym.max(0.0) / 0.09)).powi(2) * 0.22;
        col = blend_over(col, [0.22, 0.90, 0.78, glow]);
    }

    let sym_a = cov(d_sym, aa);
    if sym_a > 0.0 {
        let gt = ((py - 0.16) / 0.68).clamp(0.0, 1.0);
        col = blend_over(
            col,
            [
                mix(0.32, 0.16, gt),
                mix(0.96, 0.76, gt),
                mix(0.78, 0.90, gt),
                sym_a,
            ],
        );
    }

    col[3] = badge_a;
    col
}
