use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::Mutex;

use crate::units::Unit;
use nuclerrors::NuclErrors;
use nuclerrors::NuclResult;
use walkdir::WalkDir;

fn get_units() -> NuclResult<Vec<PathBuf>> {
    //First check /etc/nuclinit/units/
    //Then we check /home/{} users.
    //check how many users we have
    //and then do USER.join(".local/nuclinit/units") and check for every units there....
    let entries = Arc::new(Mutex::new(Vec::new()));
    let system_dir = nuclconsts::paths::UnitDirs::get_system_dir();
    let mut threads = Vec::new();
    let entries_1 = entries.clone();
    threads.push(std::thread::spawn(move || -> NuclResult<()> {
        for entry in WalkDir::new(system_dir) {
            let e = entry?;
            if !e.path().is_dir() {
                entries_1.lock()?.push(e.path().to_path_buf())
            }
        }
        Ok(())
    }));
    let mut users = Vec::new();

    WalkDir::new("/home")
        .max_depth(1)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.depth() == 1)
        .for_each(|f| users.push(f));

    for user in users {
        let path = user.path().join(".local/share/nuclinit/units");
        if !path.exists() {
            continue;
        }
        let entry = entries.clone();
        threads.push(std::thread::spawn(move || -> NuclResult<()> {
            for e in WalkDir::new(path) {
                let e = e?;
                if e.path().is_dir() {
                    continue;
                }
                entry.lock()?.push(e.path().to_path_buf())
            }
            Ok(())
        }));
    }

    for t in threads {
        t.join().unwrap()?
    }

    let e = Arc::try_unwrap(entries).unwrap().into_inner()?; //Safe because
    //there is only 1 owner here.
    Ok(e)
}

pub fn read_and_eval_units() -> NuclResult<Vec<Unit>> {
    let units = get_units()?;
    let mut vec = Vec::new();
    for unit in units.iter() {
        if unit.is_dir() {
            continue;
        }
        //Note the unwraps are safe here.
        let contents = std::fs::read_to_string(unit)?;
        //NOTE: Since the toml files were created by nuclctl(aka the tool itself), we can assume
        //that there should be no errors, and panic if there is because it means either the user
        //interfered with the toml file, or it is corrupted or an internal bug in serde_toml.
        //So Unwrap should be used here:
        let unitstruct: Unit = toml::from_str(&contents).unwrap();
        let file_name = unit.file_stem().ok_or(NuclErrors::UnitIsInvalid {
            name: unit.display().to_string(),
        })?;

        if unitstruct.get_name().as_bytes() != file_name.as_bytes() {
            return Err(NuclErrors::NameMismatch {
                filename: unit.file_name().unwrap().to_string_lossy().to_string(),
            });
        }
        vec.push(unitstruct);
    }
    Ok(vec)
}
