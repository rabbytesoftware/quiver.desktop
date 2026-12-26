use crate::domain::ConsentPermission;

fn allowed_for<'a>(
    allowed: &'a [ConsentPermission],
    asked: &'a ConsentPermission,
) -> impl Iterator<Item = &'a ConsentPermission> {
    allowed
        .iter()
        .filter(|earlier| earlier.kind == asked.kind && earlier.arrow == asked.arrow)
}

fn not_covered(
    asked: &ConsentPermission,
    allowed: &[ConsentPermission],
) -> Option<ConsentPermission> {
    if asked.ports.is_empty() {
        let is_covered = allowed_for(allowed, asked).next().is_some();
        return (!is_covered).then(|| asked.clone());
    }
    let ports: Vec<String> = asked
        .ports
        .iter()
        .filter(|port| !allowed_for(allowed, asked).any(|earlier| earlier.ports.contains(port)))
        .cloned()
        .collect();
    (!ports.is_empty()).then(|| ConsentPermission {
        ports,
        ..asked.clone()
    })
}

pub fn uncovered(
    asked: &[ConsentPermission],
    allowed: &[ConsentPermission],
) -> Vec<ConsentPermission> {
    asked
        .iter()
        .filter_map(|permission| not_covered(permission, allowed))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::INTERNET;

    fn permission(
        kind: &str,
        arrow: &str,
        ports: &[&str],
    ) -> ConsentPermission {
        ConsentPermission {
            kind: kind.into(),
            arrow: arrow.into(),
            ports: ports.iter().map(|port| (*port).to_string()).collect(),
        }
    }

    fn game(ports: &[&str]) -> ConsentPermission {
        permission(INTERNET, "game", ports)
    }

    #[test]
    fn only_what_is_new_is_left_to_ask() {
        let database = permission(INTERNET, "database", &["DB"]);
        let asked = [game(&["GAME_PORT", "QUERY_PORT"]), database.clone()];
        assert_eq!(uncovered(&asked, &[]), asked);
        assert_eq!(
            uncovered(&asked, &[game(&["GAME_PORT"])]),
            [game(&["QUERY_PORT"]), database]
        );
        assert_eq!(uncovered(&asked, &asked), []);
    }

    #[test]
    fn fewer_ports_than_before_need_no_new_answer() {
        let allowed = [game(&["GAME_PORT", "QUERY_PORT"])];
        assert_eq!(uncovered(&[game(&["GAME_PORT"])], &allowed), []);
    }

    #[test]
    fn the_same_port_of_another_arrow_or_another_kind_is_new() {
        let asked = [game(&["PORT"])];
        for allowed in [
            permission(INTERNET, "other", &["PORT"]),
            permission("camera", "game", &["PORT"]),
        ] {
            assert_eq!(uncovered(&asked, &[allowed]), asked);
        }
    }

    #[test]
    fn a_kind_without_ports_is_asked_once() {
        let camera = [permission("camera", "game", &[])];
        assert_eq!(uncovered(&camera, &[]), camera);
        assert_eq!(uncovered(&camera, &camera), []);
    }
}
