use std::fs;
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct Settings {
    pub color: String,
    pub width: f32,
    pub lifetime_ms: f32,
    pub glow: f32,
    pub sparks: bool,
    pub autostart: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            color: "#ff0000".to_string(),
            width: 2.0,
            lifetime_ms: 600.0,
            glow: 0.8,
            sparks: true,
            autostart: true,
        }
    }
}

impl Settings {
    pub fn file_path() -> PathBuf {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                return dir.join("settings.json");
            }
        }
        PathBuf::from("settings.json")
    }

    pub fn load() -> Self {
        let mut s = Self::default();
        let path = Self::file_path();
        let Ok(content) = fs::read_to_string(&path) else {
            return s;
        };

        if let Some(v) = extract_string(&content, "color") {
            if v.starts_with('#') && (v.len() == 4 || v.len() == 7) {
                s.color = v;
            }
        }
        if let Some(v) = extract_number(&content, "width") {
            s.width = v.clamp(0.5, 6.0);
        }
        if let Some(v) = extract_number(&content, "lifetime") {
            s.lifetime_ms = v.clamp(150.0, 2000.0);
        }
        if let Some(v) = extract_number(&content, "glow") {
            s.glow = v.clamp(0.0, 4.0);
        }
        if let Some(v) = extract_bool(&content, "sparks") {
            s.sparks = v;
        }
        if let Some(v) = extract_bool(&content, "autostart") {
            s.autostart = v;
        }
        s
    }

    pub fn save(&self) {
        let json = format!(
            "{{\n  \"color\": \"{}\",\n  \"width\": {:.2},\n  \"lifetime\": {:.0},\n  \"glow\": {:.2},\n  \"sparks\": {},\n  \"autostart\": {}\n}}\n",
            self.color, self.width, self.lifetime_ms, self.glow, self.sparks, self.autostart
        );
        let _ = fs::write(Self::file_path(), json);
    }

    pub fn rgb(&self) -> (u8, u8, u8) {
        hex_to_rgb(&self.color)
    }

    pub fn hue(&self) -> f32 {
        rgb_to_hue(self.rgb())
    }
}

pub fn hex_to_rgb(hex: &str) -> (u8, u8, u8) {
    let clean = hex.trim().trim_start_matches('#');
    let expanded = if clean.len() == 3 {
        let mut out = String::with_capacity(6);
        for c in clean.chars() {
            out.push(c);
            out.push(c);
        }
        out
    } else {
        clean.to_string()
    };

    if expanded.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&expanded[0..2], 16),
            u8::from_str_radix(&expanded[2..4], 16),
            u8::from_str_radix(&expanded[4..6], 16),
        ) {
            return (r, g, b);
        }
    }
    (255, 0, 0)
}

pub fn rgb_to_hue((r, g, b): (u8, u8, u8)) -> f32 {
    let rn = r as f32 / 255.0;
    let gn = g as f32 / 255.0;
    let bn = b as f32 / 255.0;
    let max = rn.max(gn).max(bn);
    let min = rn.min(gn).min(bn);
    let d = max - min;
    if d <= f32::EPSILON {
        return 0.0;
    }
    let h = if (max - rn).abs() <= f32::EPSILON {
        ((gn - bn) / d) % 6.0
    } else if (max - gn).abs() <= f32::EPSILON {
        (bn - rn) / d + 2.0
    } else {
        (rn - gn) / d + 4.0
    };
    (h * 60.0 + 360.0) % 360.0
}

pub fn hsl_to_rgb(h_deg: f32, s: f32, l: f32) -> (u8, u8, u8) {
    let h = ((h_deg % 360.0) + 360.0) % 360.0;
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;
    let (r1, g1, b1) = match h {
        h if h < 60.0 => (c, x, 0.0),
        h if h < 120.0 => (x, c, 0.0),
        h if h < 180.0 => (0.0, c, x),
        h if h < 240.0 => (0.0, x, c),
        h if h < 300.0 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    (
        ((r1 + m).clamp(0.0, 1.0) * 255.0).round() as u8,
        ((g1 + m).clamp(0.0, 1.0) * 255.0).round() as u8,
        ((b1 + m).clamp(0.0, 1.0) * 255.0).round() as u8,
    )
}

fn find_value_after_key<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("\"{}\"", key);
    let idx = json.find(&needle)?;
    let rest = &json[idx + needle.len()..];
    let colon = rest.find(':')?;
    Some(rest[colon + 1..].trim_start())
}

fn extract_string(json: &str, key: &str) -> Option<String> {
    let val = find_value_after_key(json, key)?;
    let inner = val.strip_prefix('"')?;
    let end = inner.find('"')?;
    Some(inner[..end].to_string())
}

fn extract_number(json: &str, key: &str) -> Option<f32> {
    let val = find_value_after_key(json, key)?;
    let end = val
        .find(|c: char| !matches!(c, '0'..='9' | '.' | '-' | '+' | 'e' | 'E'))
        .unwrap_or(val.len());
    val[..end].parse::<f32>().ok()
}

fn extract_bool(json: &str, key: &str) -> Option<bool> {
    let val = find_value_after_key(json, key)?;
    if val.starts_with("true") {
        Some(true)
    } else if val.starts_with("false") {
        Some(false)
    } else {
        None
    }
}
