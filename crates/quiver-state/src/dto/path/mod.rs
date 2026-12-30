mod path_status;
mod path_status_dto;

pub use path_status::PathStatus;
pub use path_status_dto::PathStatusDto;

pub fn to_path_status(dto: PathStatusDto) -> PathStatus {
    PathStatus {
        bin_dir: dto.bin_dir,
        on_path: dto.on_path == Some(true),
        configured: dto.configured == Some(true),
        files: dto.files.unwrap_or_default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dto(json: serde_json::Value) -> PathStatusDto {
        serde_json::from_value(json).unwrap()
    }

    #[test]
    fn maps_the_wire_fields() {
        let s = to_path_status(dto(serde_json::json!(
            {"bin_dir": "/home/u/.quiver/bin", "on_path": true, "configured": true, "files": ["/home/u/.zshrc"]}
        )));
        assert_eq!(
            s,
            PathStatus {
                bin_dir: "/home/u/.quiver/bin".into(),
                on_path: true,
                configured: true,
                files: vec!["/home/u/.zshrc".into()]
            }
        );
    }

    #[test]
    fn reads_a_missing_files_list_as_empty() {
        assert!(
            to_path_status(dto(serde_json::json!({"bin_dir": "/b", "files": null})))
                .files
                .is_empty()
        );
    }

    #[test]
    fn reads_anything_but_true_as_false() {
        let s = to_path_status(dto(serde_json::json!({"bin_dir": "/b"})));
        assert!(!s.on_path && !s.configured);
    }
}
