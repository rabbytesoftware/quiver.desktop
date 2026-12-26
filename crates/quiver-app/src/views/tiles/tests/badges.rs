use gpui::{Bounds, Pixels};
use quiver_state::domain::DownloadVerb;
use quiver_state::downloads::{CardJob, CardStage};

use super::*;

const NARROWEST: f32 = 190.0;
const IN_THE_SMALLEST_WINDOW: f32 = 202.0;
const ROOMY: f32 = 600.0;

struct CardOf {
    app: Entity<AppModel>,
    card: TileInput,
    width: f32,
}

impl Render for CardOf {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let card = tile("page", self.card.clone(), self.width, &self.app, cx);
        div().p(px(50.0)).child(card)
    }
}

fn with_a_job(
    stage: CardStage,
    waits_for: Option<&str>,
) -> TileInput {
    let job = CardJob {
        stage,
        verb: DownloadVerb::Switch,
        waits_for: waits_for.map(Into::into),
    };
    TileInput {
        job: Some(job),
        ..game(ArrowState::Ready)
    }
}

fn every_card_with_a_badge() -> Vec<TileInput> {
    use ArrowState::{
        Absent, Detached, Draining, Installing, Outdated, Ready, Running, Stopping, Uninstalling,
        Updating,
    };
    let states = [
        Absent,
        Detached,
        Draining,
        Installing,
        Outdated,
        Ready,
        Running,
        Stopping,
        Uninstalling,
        Updating,
    ];
    let working = TileInput {
        runs_a_method: true,
        ..game(Ready)
    };
    let counted = TileInput {
        custom_badge: Some("1,234 arrows".into()),
        ..game(Ready)
    };
    let jobs = [
        with_a_job(CardStage::Waiting, None),
        with_a_job(CardStage::Downloading, None),
        with_a_job(CardStage::Paused, None),
        with_a_job(CardStage::Installing, None),
        with_a_job(CardStage::Installing, Some("An App With A Long Name")),
    ];
    let others = [working, counted].into_iter().chain(jobs);
    states.map(game).into_iter().chain(others).collect()
}

#[gpui::test]
async fn the_words_of_every_badge_stay_beside_the_icon_of_a_narrow_card(cx: &mut TestAppContext) {
    let (app, _core) = core_app(cx).await;
    for card in every_card_with_a_badge() {
        let mut bounds = |width: f32| -> [Bounds<Pixels>; 2] {
            let (app, card) = (app.clone(), card.clone());
            let (_, window) = show(cx, |_| CardOf { app, card, width });
            ["badge", "drawn-mark"].map(|part| window.debug_bounds(part).expect(part))
        };
        let [whole, _] = bounds(ROOMY);
        for width in [NARROWEST, IN_THE_SMALLEST_WINDOW] {
            let [badge, mark] = bounds(width);
            assert!(badge.left() > mark.right(), "{width}: {card:?}");
            assert_eq!(badge.top(), whole.top(), "{width}: {card:?}");
        }
        let [badge, _] = bounds(IN_THE_SMALLEST_WINDOW);
        assert_eq!(badge.size, whole.size, "{card:?}");
    }
}
