//! Reductor independiente de la API gráfica, el proceso y el reloj de adquisición.
pub const MAX_FRAMES: usize = 120000;
pub const MAX_SECONDS: usize = 300;

#[derive(Debug, Clone, Copy)]
pub struct Frame {
    pub time_s: f64,
    pub duration_ms: f64,
}
#[derive(Debug)]
pub struct Stutter {
    pub start_s: f64,
    pub duration_ms: f64,
    pub peak_ms: f64,
    pub frames: usize,
}
#[derive(Debug)]
pub struct Report {
    pub n: usize,
    pub fps: f64,
    pub min: u32,
    pub max: u32,
    pub low1: f64,
    pub low01: f64,
    pub mean: f64,
    pub median: f64,
    pub p95: f64,
    pub p99: f64,
    pub p999: f64,
    pub sd: f64,
    pub threshold: f64,
    pub stutters: Vec<Stutter>,
    pub dropped: Option<usize>,
    pub generated: Option<usize>,
}
pub struct Window {
    frames: Vec<Frame>,
    buckets: Vec<u32>,
}
impl Window {
    pub fn new(seconds: usize) -> Result<Self, &'static str> {
        if !(1..=MAX_SECONDS).contains(&seconds) {
            return Err("Duración fuera de rango");
        }
        Ok(Self {
            frames: Vec::new(),
            buckets: vec![0; seconds],
        })
    }
    pub fn push(&mut self, frame: Frame) -> Result<(), &'static str> {
        if self.frames.len() >= MAX_FRAMES {
            return Err("Dividir la ventana en segmentos más cortos");
        }
        if !frame.time_s.is_finite()
            || frame.time_s < 0.
            || frame.time_s >= self.buckets.len() as f64
            || !frame.duration_ms.is_finite()
            || frame.duration_ms <= 0.
            || frame.duration_ms > 1e6
            || self.frames.last().is_some_and(|f| f.time_s > frame.time_s)
        {
            return Err("Cuadro o tiempo inválido");
        }
        self.buckets[frame.time_s as usize] += 1;
        self.frames.push(frame);
        Ok(())
    }
    /// counts se refieren a la fuente y ventana seleccionadas. None significa desconocido.
    pub fn finish(
        self,
        factor: f64,
        dropped: Option<usize>,
        generated: Option<usize>,
    ) -> Result<Report, &'static str> {
        let n = self.frames.len();
        if n == 0 || !factor.is_finite() || factor <= 1. {
            return Err("Sin cuadros o factor inválido");
        }
        let mut times: Vec<f64> = self.frames.iter().map(|f| f.duration_ms).collect();
        times.sort_unstable_by(f64::total_cmp);
        let pct = |p: usize| times[(p * n).div_ceil(1000) - 1];
        let median = (times[(n - 1) / 2] + times[n / 2]) / 2.;
        let mean = times.iter().sum::<f64>() / n as f64;
        let sd = (times.iter().map(|t| (t - mean).powi(2)).sum::<f64>() / n as f64).sqrt();
        let low = |d| {
            let k = n.div_ceil(d);
            1000. * k as f64 / times[n - k..].iter().sum::<f64>()
        };
        let threshold = median * factor;
        let mut stutters = Vec::<Stutter>::new();
        let mut active = false;
        for f in self.frames {
            if f.duration_ms <= threshold {
                active = false;
                continue;
            }
            if !active {
                stutters.push(Stutter {
                    start_s: f.time_s,
                    duration_ms: 0.,
                    peak_ms: 0.,
                    frames: 0,
                });
                active = true;
            }
            let last = stutters.last_mut().unwrap();
            last.duration_ms += f.duration_ms;
            last.peak_ms = last.peak_ms.max(f.duration_ms);
            last.frames += 1;
        }
        Ok(Report {
            n,
            fps: n as f64 / self.buckets.len() as f64,
            min: *self.buckets.iter().min().unwrap(),
            max: *self.buckets.iter().max().unwrap(),
            low1: low(100),
            low01: low(1000),
            mean,
            median,
            p95: pct(950),
            p99: pct(990),
            p999: pct(999),
            sd,
            threshold,
            stutters,
            dropped,
            generated,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn report(ts: &[f64]) -> Report {
        let mut w = Window::new(2).unwrap();
        for (i, &duration_ms) in ts.iter().enumerate() {
            w.push(Frame {
                time_s: i as f64 / 1000.,
                duration_ms,
            })
            .unwrap();
        }
        w.finish(2., Some(0), None).unwrap()
    }
    #[test]
    fn tail_and_events() {
        let r = report(&[10., 10., 21., 32., 10., 10., 20., 51., 10.]);
        assert_eq!((r.min, r.max, r.fps), (0, 9, 4.5));
        assert_eq!(r.low01, 1000. / 51.);
        assert_eq!(r.stutters.len(), 2);
        assert_eq!(r.stutters[0].duration_ms, 53.);
        assert_eq!((r.dropped, r.generated), (Some(0), None));
    }
    #[test]
    fn rank_and_rounding() {
        let mut ts = vec![10.; 1001];
        ts[0] = 40.;
        ts[1] = 20.;
        let r = report(&ts);
        assert_eq!(r.p999, 20.);
        assert_eq!(r.low01, 2000. / 60.);
        assert_eq!(r.low1, 11000. / 150.);
        assert_eq!(r.stutters.len(), 1)
    }
    #[test]
    fn boundaries() {
        assert!(Window::new(301).is_err());
        let mut w = Window::new(1).unwrap();
        for t in [1., -1., f64::NAN] {
            assert!(
                w.push(Frame {
                    time_s: t,
                    duration_ms: 5.
                })
                .is_err()
            );
        }
        assert!(w.finish(2., None, None).is_err());
        let mut w = Window::new(1).unwrap();
        let f = Frame {
            time_s: 0.,
            duration_ms: 10.,
        };
        for _ in 0..MAX_FRAMES {
            w.push(f).unwrap();
        }
        assert!(w.push(f).is_err());
    }
}
