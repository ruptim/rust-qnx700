use bindgen_helpers::{Builder, Renamer, rename_enum};
use glob::glob;
use regex::{self, Regex};
use std::env;
use std::io::Write;
use std::fs::File;
use std::path::PathBuf;
// use cargo_emit;
use std::process::Command;

fn main() {
    let out_dir = env::var("OUT_DIR").expect("OUT_DIR not set");
    println!("cargo:rustc-env=OUT_DIR={}", out_dir);
    let out_path = PathBuf::from(&out_dir);

    let qnx_target = env::var("QNX_TARGET").expect("QNX_TARGET not set");
    let qnx_host = env::var("QNX_HOST").expect("QNX_HOST not set");

    println!("cargo:rerun-if-changed=simulation/src");
    println!("cargo:rerun-if-changed=build.rs");

    println!(
        "cargo:rustc-link-search=native={}/x86_64/usr/lib/",
        qnx_target
    );
    println!("cargo:rustc-link-lib=dylib=c++");

    unsafe {
        std::env::set_var("CC", format!("{}/usr/bin/qcc", qnx_host));
        std::env::set_var("CXX", format!("{}/usr/bin/q++", qnx_host));
    }





    let mut build = cc::Build::new();
    build.cpp(true);
    build.compiler(format!("{}/usr/bin/q++",qnx_host));
    // build.compiler("q++");
    build.debug(false);
    build.flag("-std=c++14");
    build.flag("-g");
    build.flag("-w");
    build.flag("-D_QNX_SOURCE");

    build.flag("-DSIM_REPORT");
    build.flag("-DSIM_EXT_CTRL");
    build.flag("-DSIM_TWIN");
    #[cfg(feature = "sim-twin-b")]
    build.flag("-DSIM_TWIN_B");
    #[cfg(feature = "sim-pusher")]
    build.flag("-DSIM_PUSHER");
    #[cfg(feature = "sim-manual-start")]
    build.flag("-DSIM_MANUAL_START");
    #[cfg(feature = "show-actions")]
    build.flag("-DSIM_SHOW_ACTIONS");
    #[cfg(feature = "show-actuators")]
    build.flag("-DSIM_SHOW_ACTUATORS");
    #[cfg(feature = "show-cycle-duration")]
    build.flag("-DSIM_SHOW_CYCLE_DURATION");
     #[cfg(feature = "show-positions")]
    build.flag("-DSIM_SHOW_POSITIONS");
    #[cfg(feature = "show-report")]
    build.flag("-DSIM_SHOW_REPORT");
    #[cfg(feature = "show-roi")]
    build.flag("-DSIM_SHOW_ROI");
    #[cfg(feature = "show-sensors")]
    build.flag("-DSIM_SHOW_SENSORS");
    #[cfg(feature = "show-timestamp")]
    build.flag("-DSIM_SHOW_TIMESTAMP");

    println!("## Compiler: {:?}", build.get_compiler());

    let src_dir = "simulation/src";

    let dir_pattern = format!("{}/*", src_dir);

    for entry in glob(&dir_pattern).expect("Failed to read glob pattern") {
        match entry {
            Ok(path) => {
                build.include(path);
            }
            Err(e) => println!("Error reading file: {:?}", e),
        }
    }

    let source_pattern = format!("{}/**/*.c*", src_dir);
    for entry in glob(&source_pattern).expect("Failed to read glob pattern")
    // .chain(glob(&source_pattern).expect("Failed to read glob pattern"))
    {
        match entry {
            Ok(path) => {
                // Add each found C file to the build configuration
                build.file(path);
            }
            Err(e) => println!("Error reading file: {:?}", e),
        }
    }
    build.cpp_link_stdlib("c++");

    build.compile("festo_sim");

    /* ------------------------------------- */
    /* modifing the build library to "rename" symbols from c++ linkage  */

    fn find_names(
        output: std::process::Output,
    ) -> Result<Vec<(String, String)>, Box<dyn std::error::Error>> {
        let search_strings = vec![
            "simqnx_In32",
            "simqnx_Out32",
            "simulationStart",
            "simInterruptUnmask",
            "simInterruptMask",
            "simInterruptAttachEvent",
            "simInterruptDetach",
            "simqnx_mmap_device_io",
        ];

        let mut mangled_names: Vec<(String, String)> = vec![];

        let symbols = String::from_utf8_lossy(&output.stdout);
        for line in symbols.lines() {
            let re = regex::Regex::new(r".*T (.*)")?;

            for keyword in &search_strings {
                if line.contains(keyword) {
                    if line.contains("SimQNXIRQ") {
                        /* edge case for members of SimQNXIRQ class */
                        continue;
                    }
                    println!("cargo:warning=Line: {}", line);

                    if let Some(caps) = re.captures(line) {
                        println!("cargo:warning=Found: {}", caps.get(1).unwrap().as_str());
                        mangled_names.push((
                            caps.get(1).unwrap().as_str().to_string(),
                            keyword.to_string(),
                        ));
                    }
                }
            }
        }

        Ok(mangled_names)
    }

    println!("Modifying library!");
    let libpath = format!("{}/libfesto_sim.a", out_dir);
    let output = Command::new("nm")
        .arg(&libpath)
        .output()
        .expect("Failed to run nm");

    let mangled_names = find_names(output);

    for (mangled, newname) in mangled_names.unwrap() {
        Command::new("objcopy")
            .arg("--redefine-sym")
            .arg(format!("{}={}", mangled, newname))
            .arg(&libpath)
            .output()
            .expect("Failed to run objcopy");
    }

    // println!("cargo:rustc-link-lib=stdc++");
    println!("cargo:rustc-link-search=native={}", out_dir);
    println!("cargo:rustc-link-lib=dylib=festo_sim");
    println!(
        "cargo:rustc-link-search=native={}/x86_64/usr/lib/",
        qnx_target
    );
    println!("cargo:rustc-link-lib=dylib=c++");

    /*  ======================= bindgen ===================================== */


    /* gen header wrapper.h */

    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let dir_path = PathBuf::from(manifest_dir);
    
    let sim_path = "simulation/src";
    let dont_include = vec!["simconfparameter.h"];

    // 2. Create the wrapper.h file
    let wrapper_path = dir_path.join("wrapper.h");
    let mut f = File::create(wrapper_path).expect("Could not create wrapper.h");

    // 3. Define the glob pattern (matches "**/*.h")
    let pattern = format!("{}/**/*.h",  sim_path);

    for entry in glob(&pattern).expect("Failed to read glob pattern") {
        match entry {
            Ok(path) => {
                let path_str = path.to_string_lossy().replace('\\', "/");

                // Check exclusion list
                if !dont_include.iter().any(|&d| path_str.contains(d)) {
                    writeln!(f, "#include \"{}\"", path_str).expect("Failed to write to file");
                }
            }
            Err(e) => println!("cargo:warning=Glob error: {:?}", e),
        }
    }
    /* ------- */

    let mut renamer = Renamer::new(false);

    // rename an enum and its values
    rename_enum!(
      renamer,
      "SimConfCodes" => "SimConfCodes", // rename the enum itself
      case: Pascal,
      "showactions" => "ShowActions",
      "showcycleduration" => "ShowCycleDuration",
      "showsensors" => "ShowSensors",
      "showactuators" => "ShowActuators",
      "showpositions" => "ShowPositions",
      "showtimestamp" => "ShowTimestamp",
      "showroi" => "ShowROI",
      "showreport" => "ShowReport"
    );

    let header_path = "wrapper.h";

    // let mut sim_defines: Vec<String>;

    println!("cargo:warning=Generate Bindings!!!");

    // Create a bindgen::Builder
    let bindings = Builder::default()
        .header(header_path)
        .detect_include_paths(true)
        .opaque_type("std::.*")
        .opaque_type(".*")
        .blocklist_type("sigevent")
        // .allowlist_type("sigevent")
        // .allowlist_item("SimConfCodes")
        // .rustified_enum("SimConfCodes")
        .rustified_enum(renamer.get_regex_str())
        .allowlist_item("SIMCONFQUERRY_ISACTIVE")
        .allowlist_function("simqnx_.*")
        .allowlist_function("simInterrupt.*")
        .allowlist_function("Interrupt.*")
        .allowlist_function("simulationStart")
        .allowlist_function("simconfig_activate_parameter")
        .allowlist_function("simconfig_deactivate_parameter")
        .trust_clang_mangling(false)
        /* clang arguments */
        .clang_arg("-x") // Specify the language
        .clang_arg("c++") // Specify C++ language
        .clang_arg("-std=c++11") // Specify C++ standard
        .clang_arg("-target")
        .clang_arg("x86_64-pc-unknown")
        .clang_arg("-D__X86_64__")
        .clang_arg("-D__QNXNTO__")
        .clang_arg("-D_QNX_SOURCE")
        .clang_arg("-D__LITTLEENDIAN__")
        .clang_arg(format!("--sysroot={}/x86_64/", qnx_target))
        .clang_arg("-I./simulation/src/simulationcore/")
        .clang_arg("-I./simulation/src/simulationudpqnx/")
        .clang_arg("-I./simulation/src/simulationbase/")
        .clang_arg("-I./simulation/src/simulationadapterqnx/")
        .clang_arg(format!("-I{}/usr/include", qnx_target))
        .clang_arg(format!("-I{}/usr/include/c++/5.4.0/", qnx_target))
        .clang_arg(format!(
            "-I{}/usr/include/c++/5.4.0/x86_64-pc-nto-qnx7.0.0/pic",
            qnx_target
        ))
        .parse_callbacks(Box::new(renamer))
        // .clang_args(sim_defines)
        .generate() // Generate the bindings
        .expect("Unable to generate bindings");

    // Write the bindings to the managed OUT_DIR
    let out_bindings_path = out_path.join("bindings.rs");
    bindings
        .write_to_file(out_bindings_path)
        .expect("Couldn't write bindings!");
    println!(
        "cargo:warning=Build Script finished successfully! OUT_DIR: {}",
        out_dir
    );
}
