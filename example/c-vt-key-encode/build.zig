const std = @import("std");

pub fn build(b: *std.Build) void {
    const target = b.standardTargetOptions(.{});
    const optimize = b.standardOptimizeOption(.{});
    const use_rust_vt = b.option(
        bool,
        "use-rust-vt",
        "Link Rust ghostty-vt from ../../rust instead of Zig",
    ) orelse false;

    const run_step = b.step("run", "Run the app");

    const exe_mod = b.createModule(.{
        .target = target,
        .optimize = optimize,
    });
    exe_mod.addCSourceFiles(.{
        .root = b.path("src"),
        .files = &.{"main.c"},
    });
    exe_mod.addIncludePath(b.path("../../include"));

    var cargo_step: ?*std.Build.Step = null;
    if (use_rust_vt) {
        const profile = if (optimize == .Debug) "debug" else "release";
        const cargo = b.addSystemCommand(&.{
            "cargo",
            "build",
            "-p",
            "ghostty-vt",
            "--manifest-path",
            "../../rust/Cargo.toml",
        });
        if (optimize != .Debug) cargo.addArg("--release");
        cargo_step = &cargo.step;

        exe_mod.addLibraryPath(b.path(b.pathJoin(&.{ "../../rust/target", profile })));
        exe_mod.linkSystemLibrary("ghostty_vt", .{});
    } else {
        // You'll want to use a lazy dependency here so that ghostty is only
        // downloaded if you actually need it.
        if (b.lazyDependency("ghostty", .{
            // Setting simd to false will force a pure static build that
            // doesn't even require libc, but it has a significant performance
            // penalty. If your embedding app requires libc anyway, you should
            // always keep simd enabled.
            // .simd = false,
        })) |dep| {
            exe_mod.linkLibrary(dep.artifact("ghostty-vt"));
        }
    }

    // Exe
    const exe = b.addExecutable(.{
        .name = "c_vt_key_encode",
        .root_module = exe_mod,
    });
    exe.linkLibC();
    if (cargo_step) |step| exe.step.dependOn(step);
    b.installArtifact(exe);

    // Run
    const run_cmd = b.addRunArtifact(exe);
    run_cmd.step.dependOn(b.getInstallStep());
    if (b.args) |args| run_cmd.addArgs(args);
    run_step.dependOn(&run_cmd.step);
}
