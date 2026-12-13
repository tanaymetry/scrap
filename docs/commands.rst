Commands
========

scrap new <name>
    Create a new C++ project.

scrap init [name]
    Initialize Scrap in the current directory (no new folder created).

scrap add <library>...
    Add one or more libraries from the junkyard index.

scrap add <name> --git <url>
    Add any Git-hosted C++ library (with optional ``--tag`` and ``--include``).

scrap add <name> --local <path>
    Add a library from a local path on the system (with optional ``--include``).

scrap remove <library>...
    Remove one or more dependencies from scrap.toml.

scrap build
    Compile all sources in ``src/`` directly with ``g++`` or ``clang++``.

scrap build run
    Build and immediately execute the resulting binary.

scrap run
    Execute the previously built binary without rebuilding.

scrap list
    List available packages from the junkyard index.

scrap list <query>
    Search/filter packages by name (substring match, case-insensitive).

scrap set <key> <value>
    Update any ``[package]`` or ``[settings]`` value in scrap.toml.

scrap get <key>
    Read a configuration value from scrap.toml.

scrap status
    Show project configuration, compiler settings, and dependencies.

scrap clean
    Remove build artifacts in ``target-dir``.

scrap -v, --version
    Print version information.

scrap -U, --update
    Update scrap to the latest version from Git.
