use super::*;
#[allow(unused_imports)]
use parlor_core::visuals::*;

impl Tuning {
    pub(super) fn visual_scene(&self, ctx: &Ctx<Parlor>) -> Scene {
        let mut s = stage(self.lines(ctx), [18, 30, 40]);
        let r = &self.rank;
        if self.mode == Mode::Timed {
            gauge(
                &mut s,
                165.,
                "Time",
                (self.time_left / TIMED_SECONDS).clamp(0.0, 1.0),
                clock_words(self.time_left),
            );
            let show = 8;
            let start = r.pipes.len().saturating_sub(show);
            let slice = &r.pipes[start..];
            for (i, p) in slice.iter().enumerate() {
                let x = lane(i, slice.len());
                let height = 160. + (p.note as f32 * 5.).rem_euclid(200.);
                s.rect(
                    x - 20.,
                    490. - height,
                    40.,
                    height,
                    if p.tuned { TEAL } else { PAPER },
                );
                if start + i == r.cur {
                    s.circle(x, 535., 15., GOLD);
                }
            }
            return s;
        }
        for (i, p) in r.pipes.iter().enumerate() {
            let x = lane(i, r.pipes.len());
            let height = 180. + (p.note as f32 * 5.).rem_euclid(230.);
            s.rect(
                x - 20.,
                490. - height,
                40.,
                height,
                if p.tuned { TEAL } else { PAPER },
            );
            if i == r.cur {
                s.circle(x, 535., 15., GOLD);
            }
        }
        s
    }
}
