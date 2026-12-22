//! Конвертація у фоні - спільна для вікна і термінала.

use crate::media::{self, Opts};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::sync::{Arc, Mutex};

pub struct Job {
    pub out: PathBuf,
    share: Arc<AtomicU32>,
    stop: Arc<AtomicBool>,
    done: Arc<Mutex<Option<Result<String, String>>>>,
}

impl Job {
    /// `wake` викликається, коли є що перемалювати.
    pub fn start(input: &Path, opts: Opts, wake: impl Fn() + Send + 'static) -> Job {
        let job = Job {
            out: media::default_out(input),
            share: Default::default(),
            stop: Default::default(),
            done: Default::default(),
        };
        let (input, out) = (input.to_path_buf(), job.out.clone());
        let (share, stop, done) = (job.share.clone(), job.stop.clone(), job.done.clone());
        std::thread::spawn(move || {
            let r = media::convert(&input, &out, &opts, &stop, &mut |p| {
                share.store((p * 1000.0) as u32, Relaxed);
                wake();
            });
            *done.lock().unwrap() = Some(r.map_err(|e| e.to_string()));
            wake();
        });
        job
    }
    pub fn share(&self) -> f32 {
        self.share.load(Relaxed) as f32 / 1000.0
    }
    pub fn stop(&self) {
        self.stop.store(true, Relaxed);
    }
    pub fn result(&self) -> Option<Result<String, String>> {
        self.done.lock().unwrap().clone()
    }
}
