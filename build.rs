use std::env;
use std::f32::consts::PI;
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

    let sizes = [16u32, 24, 32, 48, 256];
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

fn sd_round_box_4(
    px: f32,
    py: f32,
    cx: f32,
    cy: f32,
    hx: f32,
    hy: f32,
    r_tr: f32,
    r_br: f32,
    r_tl: f32,
    r_bl: f32,
) -> f32 {
    let rx = px - cx;
    let ry = py - cy;
    let r = if rx > 0.0 {
        if ry < 0.0 { r_tr } else { r_br }
    } else if ry < 0.0 {
        r_tl
    } else {
        r_bl
    };
    let qx = rx.abs() - hx + r;
    let qy = ry.abs() - hy + r;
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

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn sample_icon(px: f32, py: f32, aa: f32) -> [f32; 4] {
    // 1. 深石板蓝圆角背景徽章
    let d_badge = sd_round_box_4(px, py, 0.50, 0.50, 0.44, 0.44, 0.21, 0.21, 0.21, 0.21);
    let badge_a = cov(d_badge, aa);
    if badge_a <= 0.0 {
        return [0.0; 4];
    }
    let bg_t = ((py - 0.06) / 0.88).clamp(0.0, 1.0);
    let mut col = [
        mix(0.16, 0.09, bg_t),
        mix(0.19, 0.11, bg_t),
        mix(0.25, 0.15, bg_t),
        badge_a,
    ];

    // 柔和内描边，深色任务栏上也能看清边界
    let rim_d = (d_badge + 0.012).abs() - 0.008;
    col = blend_over(col, [1.0, 1.0, 1.0, cov(rim_d, aa) * 0.14]);

    // 2. 杯把（先画，左端自然藏在杯身后）
    let d_handle_box =
        sd_round_box_4(px, py, 0.645, 0.565, 0.110, 0.075, 0.068, 0.068, 0.068, 0.068);
    let d_handle = d_handle_box.abs() - 0.030;
    let handle_a = cov(d_handle, aa);
    if handle_a > 0.0 {
        col = blend_over(col, [0.90, 0.86, 0.80, handle_a]);
    }

    // 3. 暖白咖啡杯主体
    let d_cup = sd_round_box_4(px, py, 0.43, 0.58, 0.22, 0.155, 0.025, 0.125, 0.025, 0.125);
    let cup_a = cov(d_cup, aa);
    if cup_a > 0.0 {
        let tx = ((px - 0.21) / 0.44).clamp(0.0, 1.0);
        let ty = ((py - 0.425) / 0.31).clamp(0.0, 1.0);
        let shade = 0.04 * ty;
        col = blend_over(
            col,
            [
                mix(0.99, 0.88, tx) - shade,
                mix(0.97, 0.83, tx) - shade,
                mix(0.94, 0.77, tx) - shade,
                cup_a,
            ],
        );
    }

    // 4. 杯碟
    let d_saucer = sd_segment(px, py, 0.21, 0.815, 0.65, 0.815) - 0.028;
    let saucer_a = cov(d_saucer, aa);
    if saucer_a > 0.0 {
        col = blend_over(col, [0.89, 0.85, 0.79, saucer_a]);
    }

    // 5. 三道琥珀金热气（居中加高）
    if py < 0.42 && px > 0.18 && px < 0.68 {
        let plumes = [
            (0.295f32, 0.215f32, 0.355f32),
            (0.430f32, 0.175f32, 0.355f32),
            (0.565f32, 0.215f32, 0.355f32),
        ];
        let mut d_steam = 1.0f32;
        let steps = 10usize;
        for (x0, y_top, y_bot) in plumes {
            let mut prev_x = x0;
            let mut prev_y = y_bot;
            for i in 1..=steps {
                let t = i as f32 / steps as f32;
                let nx = x0 + 0.022 * (t * 2.0 * PI).sin();
                let ny = y_bot - t * (y_bot - y_top);
                d_steam = d_steam.min(sd_segment(px, py, prev_x, prev_y, nx, ny));
                prev_x = nx;
                prev_y = ny;
            }
        }
        d_steam -= 0.026;
        let steam_a = cov(d_steam, aa);
        if steam_a > 0.0 {
            let st = ((py - 0.15) / 0.23).clamp(0.0, 1.0);
            col = blend_over(
                col,
                [
                    mix(1.00, 1.00, st),
                    mix(0.82, 0.55, st),
                    mix(0.40, 0.22, st),
                    steam_a,
                ],
            );
        }
    }

    col[3] = badge_a;
    col
}
