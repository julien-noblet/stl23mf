use std::path::{Path, PathBuf};
use walkdir::WalkDir;

pub fn discover_files<P: AsRef<Path>>(root: P, recursive: bool) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let root = root.as_ref();

    if root.is_file() {
        files.push(root.to_path_buf());
        return files;
    }

    let walker = if recursive {
        WalkDir::new(root)
    } else {
        WalkDir::new(root).max_depth(1)
    };

    for entry in walker.into_iter().filter_map(|e| e.ok()) {
        if entry.file_type().is_file() {
            let path = entry.path();
            if let Some(ext) = path.extension() {
                if ext == "stl" || ext == "3mf" {
                    files.push(path.to_path_buf());
                }
            }
        }
    }

    files
}

pub fn get_output_path(input_path: &Path, input_root: &Path, output_root: &Path) -> PathBuf {
    if input_path == input_root && input_path.is_file() {
        if output_root.is_dir()
            || output_root
                .to_str()
                .map(|s| s.ends_with('/'))
                .unwrap_or(false)
        {
            let mut output = output_root.join(input_path.file_name().unwrap());
            output.set_extension("3mf");
            return output;
        } else {
            let mut output = output_root.to_path_buf();
            output.set_extension("3mf");
            return output;
        }
    }

    let relative = input_path.strip_prefix(input_root).unwrap_or(input_path);
    let mut output = output_root.join(relative);
    output.set_extension("3mf");
    output
}
