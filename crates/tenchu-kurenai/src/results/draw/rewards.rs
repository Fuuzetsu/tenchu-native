use super::*;
use crate::math::sin_cos;
use tenchu_assets::kurenai::items::BASE;

impl Results {
    pub(super) fn item_panel(&self, out: &mut Vec<Quad>, art: &Art) {
        let g = &art.results;
        let r = &self.rewards;
        for (s, &dx) in g.bg[..2].iter().zip(&r.panel_offset) {
            let [x, y] = s.pos.map(f32::from);
            let [u, v] = s.uv.map(f32::from);
            let [w, h] = s.size.map(f32::from);
            let x = x + fixed(dx);
            out.push(rect(
                art.extra(5),
                [x, y * 0.5, x + w, (y + h) * 0.5],
                [u + 0.5, v + 0.5, u + w - 1., v + h - 1.],
            ));
        }
        for i in [0, 6] {
            out.push(g.items[i].quad(art, 30, 0));
        }
        for group in 0..=r.draw_group.min(2) {
            if r.groups[group].is_empty() {
                continue;
            }
            out.push(g.items[group + 1].quad(art, 30, 0));
            for (i, reward) in r.groups[group].iter().take(r.draw_shown[group]).enumerate() {
                let at = |n: usize| (f32::from(g.x[n][i]), f32::from(g.y[n][group]) / 2.);
                let (x, y) = at(0);
                let uv = g.icons[(reward.item - BASE) as usize];
                out.push(rect(art.page(3), [x, y, x + 26., y + 16.], uv));
                let (x, y) = at(1);
                let u = f32::from(reward.count) * 14.;
                out.push(rect(
                    art.page(3),
                    [x, y, x + 11., y + 6.],
                    [u, 227., u + 13., 252.],
                ));
            }
        }
        if r.draw_group == 3
            && let Some(first) = r.groups[3].first()
        {
            for i in [4, 5] {
                out.push(g.items[i].quad(art, 30, 0));
            }
            for s in &g.special[(first.item - 10030) as usize][..2] {
                out.push(s.quad(art, 3, 0));
            }
        }
        for leaf in r.leaves.iter().filter(|p| p.visible) {
            let mut q = rect(art.extra(6), [-7., -7., 7., 7.], [0.5, 0.5, 63., 63.]);
            let [x, y] = leaf.position;
            let (_, cy) = sin_cos(leaf.rotation[0]);
            let (sz, cz) = sin_cos(leaf.rotation[1]);
            for p in &mut q.xy {
                let [a, b] = *p;
                let tx = (a * (cz * cy * leaf.scale) + b * (-sz * leaf.scale)) + x;
                let ty = (a * (sz * cy * leaf.scale) + b * (cz * leaf.scale)) + y;
                *p = [
                    fixed(1792. + 0.8 * tx) - 1792.,
                    fixed(1936. + 0.5 * ty) - 1936.,
                ];
            }
            out.push(q);
        }
    }
}
