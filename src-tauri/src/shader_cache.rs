use serde::Serialize;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Debug, Clone, Serialize)]
pub struct ShaderCacheLocation {
    pub id: String,
    pub label: String,
    pub path: String,
    pub size_bytes: u64,
    pub file_count: usize,
    pub exists: bool,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct ShaderCacheSummary {
    pub locations: Vec<ShaderCacheLocation>,
    pub total_bytes: u64,
    pub total_files: usize,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct ShaderCacheClearResult {
    pub removed_files: usize,
    pub skipped_files: usize,
    pub freed_bytes: u64,
    pub cleared_locations: Vec<String>,
}

const STAR_CITIZEN_CACHE_SUBDIRS: [&str; 4] = [
    "shaders",
    "vulkanshadercache",
    "pipelinecache",
    "vk_pso_cache",
];

const GENERIC_GAME_CACHE_SUBDIRS: [&str; 5] = [
    "shadercache",
    "shader_cache",
    "vulkanshadercache",
    "vk_pso_cache",
    "pipelinecache",
];

fn local_app_data_dir() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
}

fn dir_stats(dir: &Path) -> (u64, usize) {
    if !dir.is_dir() {
        return (0, 0);
    }
    let mut bytes = 0u64;
    let mut files = 0usize;
    for entry in WalkDir::new(dir).follow_links(false).into_iter().flatten() {
        if entry.file_type().is_file() {
            files += 1;
            if let Ok(meta) = entry.metadata() {
                bytes = bytes.saturating_add(meta.len());
            }
        }
    }
    (bytes, files)
}

/// Safely removes all files and empty subdirectories inside `dir`, keeping `dir` itself intact
/// (or removing `dir` if `remove_root` is true) and gracefully skipping files locked by running processes.
fn clear_directory_contents(dir: &Path, remove_root: bool) -> (usize, usize, u64) {
    if !dir.is_dir() {
        return (0, 0, 0);
    }
    let mut removed = 0usize;
    let mut skipped = 0usize;
    let mut freed = 0u64;

    // Walk bottom-up so subdirectories are emptied before attempting removal
    let entries: Vec<_> = WalkDir::new(dir)
        .min_depth(1)
        .contents_first(true)
        .follow_links(false)
        .into_iter()
        .flatten()
        .collect();

    for entry in entries {
        let path = entry.path();
        if entry.file_type().is_file() {
            let len = entry.metadata().map(|m| m.len()).unwrap_or(0);
            match fs::remove_file(path) {
                Ok(()) => {
                    removed += 1;
                    freed = freed.saturating_add(len);
                }
                Err(_) => {
                    skipped += 1;
                }
            }
        } else if entry.file_type().is_dir() {
            let _ = fs::remove_dir(path);
        }
    }

    if remove_root && skipped == 0 {
        let _ = fs::remove_dir(dir);
    }

    (removed, skipped, freed)
}

fn collect_gpu_cache_candidates() -> Vec<(String, String, PathBuf, bool)> {
    let mut out = Vec::new();
    let Some(local) = local_app_data_dir() else {
        return out;
    };

    // Always list NVIDIA & DirectX standard caches on Windows
    out.push((
        "nvidia_dxcache".to_string(),
        "NVIDIA DXCache".to_string(),
        local.join("NVIDIA").join("DXCache"),
        true,
    ));
    out.push((
        "nvidia_glcache".to_string(),
        "NVIDIA GLCache".to_string(),
        local.join("NVIDIA").join("GLCache"),
        true,
    ));
    out.push((
        "windows_d3dscache".to_string(),
        "DirectX Shader Cache (D3DSCache)".to_string(),
        local.join("D3DSCache"),
        true,
    ));

    // Include AMD / Intel caches if present on this system
    for (id, label, path) in [
        ("amd_dxcache", "AMD DXCache", local.join("AMD").join("DxCache")),
        ("amd_vkcache", "AMD Vulkan Cache", local.join("AMD").join("VkCache")),
        ("intel_shadercache", "Intel Shader Cache", local.join("Intel").join("ShaderCache")),
    ] {
        if path.is_dir() {
            out.push((id.to_string(), label.to_string(), path, false));
        }
    }

    out
}

pub fn get_gpu_shader_cache_summary() -> ShaderCacheSummary {
    let mut summary = ShaderCacheSummary::default();
    for (id, label, path, always_show) in collect_gpu_cache_candidates() {
        let exists = path.is_dir();
        if !exists && !always_show {
            continue;
        }
        let (size_bytes, file_count) = dir_stats(&path);
        summary.total_bytes = summary.total_bytes.saturating_add(size_bytes);
        summary.total_files = summary.total_files.saturating_add(file_count);
        summary.locations.push(ShaderCacheLocation {
            id,
            label,
            path: path.to_string_lossy().to_string(),
            size_bytes,
            file_count,
            exists,
        });
    }
    summary
}

pub fn clear_gpu_shader_caches(location_ids: Option<Vec<String>>) -> ShaderCacheClearResult {
    let filter: Option<HashSet<String>> = location_ids.map(|ids| ids.into_iter().collect());
    let mut res = ShaderCacheClearResult::default();

    for (id, label, path, _) in collect_gpu_cache_candidates() {
        if let Some(ref f) = filter {
            if !f.contains(&id) {
                continue;
            }
        }
        if !path.is_dir() {
            continue;
        }
        let (rem, skip, freed) = clear_directory_contents(&path, false);
        res.removed_files += rem;
        res.skipped_files += skip;
        res.freed_bytes = res.freed_bytes.saturating_add(freed);
        if rem > 0 {
            res.cleared_locations.push(label);
        }
    }

    res
}

fn find_star_citizen_cache_dirs(local_app_data: &Path) -> Vec<(String, PathBuf)> {
    let mut found = Vec::new();
    let sc_root = local_app_data.join("Star Citizen");
    let Ok(entries) = fs::read_dir(&sc_root) else {
        return found;
    };

    for entry in entries.flatten() {
        let folder = entry.path();
        if !folder.is_dir() {
            continue;
        }
        let folder_name = entry.file_name().to_string_lossy().to_string();
        let Ok(children) = fs::read_dir(&folder) else {
            continue;
        };
        for child in children.flatten() {
            let cpath = child.path();
            if !cpath.is_dir() {
                continue;
            }
            let cname = child.file_name().to_string_lossy().to_string();
            let clower = cname.to_ascii_lowercase();
            if STAR_CITIZEN_CACHE_SUBDIRS.contains(&clower.as_str()) {
                found.push((format!("Star Citizen ({}) / {}", folder_name, cname), cpath));
            }
        }
    }
    found
}

fn find_game_cache_dirs(
    game_name: &str,
    game_path: &Path,
    launcher: &str,
    app_id: Option<&str>,
) -> Vec<(String, PathBuf)> {
    let mut found: Vec<(String, PathBuf)> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    let mut push_unique = |label: String, path: PathBuf| {
        let norm = path.to_string_lossy().to_ascii_lowercase();
        if path.is_dir() && seen.insert(norm) {
            found.push((label, path));
        }
    };

    let name_lower = game_name.to_ascii_lowercase();
    let path_lower = game_path.to_string_lossy().to_ascii_lowercase();
    let is_star_citizen = launcher.eq_ignore_ascii_case("rsi")
        || name_lower.contains("star citizen")
        || path_lower.contains("starcitizen");

    if is_star_citizen {
        if let Some(local) = local_app_data_dir() {
            for (label, p) in find_star_citizen_cache_dirs(&local) {
                push_unique(label, p);
            }
        }
    }

    // Steam per-game shader cache: <steamapps>/shadercache/<appid>
    if let Some(aid) = app_id {
        if aid.chars().all(|c| c.is_ascii_digit()) && !aid.is_empty() {
            // Walk up from game_path to find `steamapps`
            for anc in game_path.ancestors() {
                if anc
                    .file_name()
                    .and_then(|n| n.to_str())
                    .map(|n| n.eq_ignore_ascii_case("steamapps"))
                    .unwrap_or(false)
                {
                    let sc_dir = anc.join("shadercache").join(aid);
                    if sc_dir.is_dir() {
                        push_unique(format!("Steam Shader Cache ({})", aid), sc_dir);
                    }
                    break;
                }
            }
        }
    }

    // Generic shader cache folders inside the game directory (depth <= 2)
    if game_path.is_dir() {
        for entry in WalkDir::new(game_path)
            .min_depth(1)
            .max_depth(2)
            .follow_links(false)
            .into_iter()
            .flatten()
        {
            if !entry.file_type().is_dir() {
                continue;
            }
            let cname = entry.file_name().to_string_lossy().to_string();
            let clower = cname.to_ascii_lowercase();
            if GENERIC_GAME_CACHE_SUBDIRS.contains(&clower.as_str()) {
                push_unique(format!("Game Cache ({})", cname), entry.into_path());
            }
        }
    }

    found
}

pub fn get_game_shader_cache_summary(
    game_name: &str,
    game_path: &Path,
    launcher: &str,
    app_id: Option<&str>,
) -> ShaderCacheSummary {
    let mut summary = ShaderCacheSummary::default();
    for (idx, (label, path)) in find_game_cache_dirs(game_name, game_path, launcher, app_id)
        .into_iter()
        .enumerate()
    {
        let (size_bytes, file_count) = dir_stats(&path);
        summary.total_bytes = summary.total_bytes.saturating_add(size_bytes);
        summary.total_files = summary.total_files.saturating_add(file_count);
        summary.locations.push(ShaderCacheLocation {
            id: format!("game_cache_{}", idx),
            label,
            path: path.to_string_lossy().to_string(),
            size_bytes,
            file_count,
            exists: true,
        });
    }
    summary
}

pub fn clear_game_shader_cache(
    game_name: &str,
    game_path: &Path,
    launcher: &str,
    app_id: Option<&str>,
) -> ShaderCacheClearResult {
    let mut res = ShaderCacheClearResult::default();
    for (label, path) in find_game_cache_dirs(game_name, game_path, launcher, app_id) {
        let (rem, skip, freed) = clear_directory_contents(&path, true);
        res.removed_files += rem;
        res.skipped_files += skip;
        res.freed_bytes = res.freed_bytes.saturating_add(freed);
        if rem > 0 {
            res.cleared_locations.push(label);
        }
    }
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn star_citizen_cache_discovery_preserves_graphics_settings() {
        let tmp = std::env::temp_dir().join("dlss_mgr_test_sc_cache");
        let _ = fs::remove_dir_all(&tmp);
        let sc_ver = tmp.join("Star Citizen").join("starcitizen_(sc-alpha-4.10.0)_test");
        let shaders = sc_ver.join("shaders");
        let vk = sc_ver.join("vulkanshadercache");
        let gfx = sc_ver.join("GraphicsSettings");
        fs::create_dir_all(&shaders).unwrap();
        fs::create_dir_all(&vk).unwrap();
        fs::create_dir_all(&gfx).unwrap();
        fs::write(shaders.join("a.bin"), vec![1u8; 128]).unwrap();
        fs::write(vk.join("pso.cache"), vec![2u8; 256]).unwrap();
        fs::write(gfx.join("GraphicsSettings.json"), b"{}").unwrap();

        let found = find_star_citizen_cache_dirs(&tmp);
        assert_eq!(found.len(), 2);
        assert!(found.iter().all(|(_, p)| !p.ends_with("GraphicsSettings")));

        for (_, p) in found {
            let (rem, skip, freed) = clear_directory_contents(&p, true);
            assert_eq!(rem, 1);
            assert_eq!(skip, 0);
            assert!(freed >= 128);
        }
        assert!(gfx.join("GraphicsSettings.json").is_file());
        let _ = fs::remove_dir_all(&tmp);
    }
}
