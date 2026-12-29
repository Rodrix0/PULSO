use pulso_metricas::{Frame, Window};
use std::io::{self, BufRead};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() != 4 {
        return Err(
            "Uso: pulso-metricas segundos factor descartados|- generados|- < tiempo_y_ms".into(),
        );
    }
    let seconds = args[0].parse()?;
    let mut win = Window::new(seconds)?;
    for line in io::stdin().lock().lines() {
        let line = line?;
        let (a, b) = line.split_once(',').ok_or("Falta tiempo o duración")?;
        win.push(Frame {
            time_s: a.parse()?,
            duration_ms: b.parse()?,
        })?;
    }
    let count = |s: &str| {
        if s == "-" {
            Ok(None)
        } else {
            s.parse::<usize>().map(Some)
        }
    };
    let r = win.finish(args[1].parse()?, count(&args[2])?, count(&args[3])?)?;
    println!(
        "n,fps,min_fps,max_fps,low1,low01,media_ms,mediana_ms,p95_ms,p99_ms,p999_ms,sd_ms,cv_pct,umbral_ms,tirones,tirones_min,duracion_ms,descartados,generados"
    );
    let optional = |v: Option<usize>| v.map(|x| x.to_string()).unwrap_or_default();
    println!(
        "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
        r.n,
        r.fps,
        r.min,
        r.max,
        r.low1,
        r.low01,
        r.mean,
        r.median,
        r.p95,
        r.p99,
        r.p999,
        r.sd,
        r.sd * 100. / r.mean,
        r.threshold,
        r.stutters.len(),
        60. * r.stutters.len() as f64 / seconds as f64,
        r.stutters.iter().map(|x| x.duration_ms).sum::<f64>(),
        optional(r.dropped),
        optional(r.generated)
    );
    println!("inicio_s,duracion_ms,pico_ms,cuadros");
    for s in r.stutters {
        println!("{},{},{},{}", s.start_s, s.duration_ms, s.peak_ms, s.frames);
    }
    Ok(())
}
