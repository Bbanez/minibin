use crate::utils::{args::Args, fs::FS, panic::panic_on_error};

pub fn clear(args: &Args) {
    let fs = FS::new(Some(args.output.clone()));
    let tree = panic_on_error(
        fs.file_tree(&[], &[]),
        Some("Failed to read output directory."),
    );
    for i in 0..tree.len() {
        let node = &tree[i];
        if node.rel_path.starts_with("obj_")
            || node.rel_path.starts_with("enum_")
            || node.rel_path.starts_with("minibin_")
        {
            println!("Removing file: {}", node.rel_path);
            let p = vec![node.abs_path.as_str()];
            panic_on_error(
                fs.delete(&p),
                Some(format!("Failed to delete file: {}", node.rel_path)),
            );
        }
    }
}
