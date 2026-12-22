use super::{deploy::*, *};
use file::Indexed;
use sha2::{Digest, Sha256};
use std::{
    cell::Cell,
    io::{self, Read, Seek, SeekFrom},
    process::Command,
    rc::Rc,
};

#[derive(Default, Clone, Copy)]
struct Meter {
    bytes: usize,
    reads: usize,
    seeks: usize,
}
struct Counted(fs::File, Rc<Cell<Meter>>);
impl Read for Counted {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.0.read(buf)?;
        let mut m = self.1.get();
        m.bytes += n;
        m.reads += 1;
        self.1.set(m);
        Ok(n)
    }
}
impl Seek for Counted {
    fn seek(&mut self, where_: SeekFrom) -> io::Result<u64> {
        let mut m = self.1.get();
        m.seeks += 1;
        self.1.set(m);
        self.0.seek(where_)
    }
}
struct Opened {
    archive: Option<Indexed>,
    zip: Option<zip::ZipArchive<Counted>>,
    meter: Rc<Cell<Meter>>,
    init: Meter,
    w: Weights,
}
impl Deployment<'_> {
    fn open(&self) -> Result<Opened> {
        let path = self.dir.join("bundle");
        let mut archive = None;
        let mut zip = None;
        let meter = Rc::new(Cell::new(Meter::default()));
        let mut init = Meter::default();
        let w = if internal(self.mode) && !matches!(self.mode, "caller" | "sidecar") {
            let (file, w) = Indexed::embedded(&path)?;
            archive = Some(file);
            w
        } else {
            if internal(self.mode) {
                archive = Some(Indexed::open(&path)?)
            }
            if self.mode.ends_with("zip") {
                zip = Some(zip::ZipArchive::new(Counted(
                    fs::File::open(&path)?,
                    meter.clone(),
                ))?);
                init = meter.take();
            }
            if matches!(self.mode, "caller" | "png-code") {
                Weights::new(self.w.values.clone())?
            } else {
                let w = manifest(&self.dir.join("weights"))?;
                init.reads += 1;
                init.bytes += 8 * w.values.len() + 1;
                w
            }
        };
        if let Some(f) = &archive {
            if f.count != w.values.len() {
                return Err("weight count mismatch".into());
            }
            init.bytes += f.metadata.bytes;
            init.reads += f.metadata.reads;
            init.seeks += f.metadata.reads;
        }
        Ok(Opened {
            archive,
            zip,
            meter,
            init,
            w,
        })
    }
    fn read(&self, reader: &mut Opened, i: usize) -> Result<(Vec<u8>, Meter, f64, f64)> {
        let t = Instant::now();
        if let Some(f) = reader.archive.as_mut() {
            let (x, s) = f.decode(i)?;
            let elapsed = t.elapsed().as_secs_f64() * 1e6;
            return Ok((
                x,
                Meter {
                    bytes: s.bytes,
                    reads: s.reads,
                    seeks: s.reads,
                },
                s.lookup_us,
                (elapsed - s.io_us - s.lookup_us).max(0.),
            ));
        }
        let (bytes, m, lookup) = if let Some(zip) = reader.zip.as_mut() {
            let mut file = zip.by_name(&i.to_string())?;
            let lookup = t.elapsed().as_secs_f64() * 1e6;
            let mut buf = vec![];
            file.read_to_end(&mut buf)?;
            (buf, reader.meter.take(), lookup)
        } else {
            let path = if self.mode.ends_with("tar") {
                self.dir.join("bundle")
            } else {
                self.dir.join(i.to_string())
            };
            let lookup = t.elapsed().as_secs_f64() * 1e6;
            let buf = fs::read(path)?;
            let m = Meter {
                bytes: buf.len(),
                reads: 1,
                seeks: 0,
            };
            (buf, m, lookup)
        };
        let (x, dt) = timed(|| decode(self.mode, bytes, self.side, i))?;
        Ok((x, m, lookup, dt))
    }
    fn validate(&self, size: &mut Size) -> Result<()> {
        let mut r = self.open()?;
        assert_eq!(r.w.values, self.w.values);
        let mut total = 0.;
        if r.archive.is_some() {
            size.meta = r.init.bytes;
        }
        let mut raw = if r.archive.is_some() {
            fs::read(self.dir.join("bundle"))?
        } else {
            vec![]
        };
        if !matches!(self.mode, "caller" | "sidecar") && r.archive.is_some() {
            raw.truncate(raw.len() - size.prob)
        }
        let view = if raw.is_empty() {
            None
        } else {
            Some(Layout::parse(&raw)?)
        };
        for (i, x) in self.data.iter().enumerate() {
            let (y, io, _, _) = self.read(&mut r, i)?;
            if *x != y {
                return Err(format!("pixel or source mismatch at {i}").into());
            }
            if let Some(layout) = &view {
                let (g, j) = layout.locate(i)?;
                let (access, refs, _) = g.access(j)?;
                assert_eq!(io.bytes + g.inner.metadata_size(), access);
                assert_eq!(io.reads, 1 + refs);
                total += (size.prob + 1 + 5 * layout.0.len() + access) as f64
                    * self.w.values[i] as f64
                    / self.w.total as f64;
            }
        }
        if view.is_some() {
            assert!((total - size.ec).abs() < 1e-5)
        }
        Ok(())
    }
    fn measure(
        &self,
        seed: u64,
        size: &Size,
        encode: f64,
        peak: i64,
        scenario: &str,
        pattern: &str,
    ) -> Result<()> {
        let mut state = seed;
        let mut moved = self.w.values.clone();
        moved.rotate_right(1);
        let moved = Weights::new(moved)?;
        let n = match pattern {
            "once" => 1,
            "ten" => 10,
            _ => 100,
        };
        let (mut reader, open) = timed(|| self.open())?;
        let mut io = reader.init;
        let mut sample = 0.;
        let mut lookup = 0.;
        let mut decode = 0.;
        let mut times = vec![];
        let mut previous = 0;
        for t in 0..n {
            let begin = Instant::now();
            let w = if pattern == "change" && t >= 50 {
                &moved
            } else {
                &reader.w
            };
            let i = if pattern == "local" && t % 10 != 0 {
                previous
            } else {
                w.sample_index(&mut state)
            };
            sample += begin.elapsed().as_secs_f64() * 1e6;
            previous = i;
            let (x, m, l, d) = self.read(&mut reader, i)?;
            times.push(begin.elapsed().as_secs_f64() * 1e6);
            if x != self.data[i] {
                return Err("wrong retrieval".into());
            }
            io.bytes += m.bytes;
            io.reads += m.reads;
            io.seeks += m.seeks;
            lookup += l;
            decode += d;
        }
        let elapsed = open + times.iter().sum::<f64>();
        println!(
            "{},{scenario},{pattern},{n},{},{},{},{},{},{encode},{peak},{open},{sample},{lookup},{decode},{elapsed},{},{},{},{},{},{},{},{}",
            self.mode,
            size.total,
            size.meta,
            size.prob,
            size.min,
            size.ec,
            io.bytes,
            io.reads,
            io.seeks,
            reader.init.bytes,
            reader.init.reads,
            crate::percentile(&times, 0.5),
            crate::percentile(&times, 0.95),
            peak_bytes()?
        );
        Ok(())
    }
}

pub(super) fn first(args: &[String]) -> Result<()> {
    let [path, seed] = args else {
        return Err("first path seed".into());
    };
    let mut state = seed.parse()?;
    let begin = Instant::now();
    let (mut f, w) = Indexed::embedded(Path::new(path))?;
    let (i, x) = f.random(&w, &mut state)?;
    let elapsed = begin.elapsed().as_secs_f64() * 1e6;
    println!("{i},{elapsed},{},{:x}", peak_bytes()?, Sha256::digest(x));
    Ok(())
}

pub(super) fn experiment(data: &[Vec<u8>], side: u32, seed: u64, args: &[String]) -> Result<()> {
    let [method, scenario, out, scope] = args else {
        return Err("method scenario dir scope".into());
    };
    let cases = bench::workloads(data.len(), seed)?;
    let custom;
    let w = if scenario.contains(',') {
        custom = Weights::parse(scenario)?;
        &custom
    } else {
        &cases
            .iter()
            .find(|x| x.0 == *scenario)
            .ok_or("unknown workload")?
            .1
    };
    if w.values.len() != data.len() {
        return Err("weight count mismatch".into());
    }
    let dir = Path::new(out);
    fs::create_dir(dir)?;
    let deployment = Deployment {
        dir,
        mode: method,
        data,
        side,
        w,
    };
    let (mut size, encode) = timed(|| deployment.encode())?;
    let peak = peak_bytes()?;
    let actual = fs::read_dir(dir)?
        .map(|r| r.and_then(|e| e.metadata()).map(|m| m.len() as usize))
        .sum::<io::Result<usize>>()?;
    assert_eq!(size.total, actual);
    assert!(size.min == 0 || size.total <= size.min * 105 / 100);
    deployment.validate(&mut size)?;
    if scope == "pack" {
        return Ok(());
    }
    let patterns: &[&str] = if scope == "loops" {
        &["once", "ten", "hundred", "local", "change"]
    } else {
        &["once", "ten"]
    };
    for p in patterns {
        deployment.measure(seed, &size, encode, peak, scenario, p)?
    }
    if method == "robust" {
        let result = Command::new(std::env::current_exe()?)
            .args(["phase42", "first"])
            .arg(dir.join("bundle"))
            .arg(seed.to_string())
            .output()?;
        if !result.status.success() {
            return Err("child process failed".into());
        }
        let row = String::from_utf8(result.stdout)?;
        let i = w.sample_index(&mut seed.clone());
        let fields = row.trim().split(',').collect::<Vec<_>>();
        assert_eq!(fields[0], i.to_string());
        assert_eq!(fields[3], format!("{:x}", Sha256::digest(&data[i])));
        fs::write(dir.join("observation.csv"), row)?;
    }
    Ok(())
}
