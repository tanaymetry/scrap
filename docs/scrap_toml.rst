scrap.toml Reference
====================

Example ``scrap.toml``:

.. code-block:: toml

   [package]
   name = "myapp"
   version = "0.1.0"
   cxx-standard = "c++20"          # c++17 | c++20 | c++23
   compiler = "auto"               # auto | gcc | clang | <path>
   opt-level = "2"                 # 0 | 1 | 2 | 3 | s | fast | g
   warnings = "all"                # none | all | as-errors

   [dependencies]
   fmt = "11.0.2"
   nlohmann_json = "v3.11.3"

   [settings]
   verbose = false                 # Print exact compiler invocations
   parallel = true
   build-cache = true              # Skip rebuild when nothing changed
   target-dir = "target"           # Output directory for compiled binaries

[package]
--------------------------

``name``
   Project name.

``version``
   Project version string.

``cxx-standard``
   One of: ``c++17``, ``c++20``, ``c++23``.

``compiler``
   ``auto``, ``gcc``, ``clang``, or a path to a C++ compiler.

``opt-level``
   Optimization level: ``0``, ``1``, ``2``, ``3``, ``s``, ``fast``, ``g``.

``warnings``
   One of: ``none``, ``all``, ``as-errors``.

[dependencies]
--------------

Each entry maps a library name to a version string (junkyard index) or an
inline table (Git or local dependency):

.. code-block:: toml

   [dependencies]
   fmt = "11.0.2"
   catch2 = { git = "https://github.com/catchorg/Catch2.git", tag = "v3.7.1", include = "src" }
   mylib = { path = "/home/user/libs/mylib", include = "include" }

[settings]
----------

``verbose``
   Print exact compiler invocations.

``parallel``
   Unused reserved setting.

``build-cache``
   Skip rebuild when source and configuration are unchanged.

``target-dir``
   Output directory for compiled binaries.
