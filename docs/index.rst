.. raw:: html

   <div class="banner" align="center">
     <img src="_static/banner.png" alt="scrap banner" />
   </div>

A simple, fast, and scrappy C++ package manager.

Scrap gives you a Cargo-like workflow for C++ without generating
``CMakeLists.txt``, ``Makefile``, or Ninja files. It manages your project
configuration in ``scrap.toml``, fetches Git dependencies automatically, wires
up ``-I`` include paths, and invokes ``g++`` or ``clang++`` directly.

Installation
------------

.. toctree::
   :maxdepth: 2

   installation

Prerequisites
-------------

- A C++ compiler: **g++** (GCC) or **clang++** (Clang)
- **git** (used to fetch library dependencies)

Quick Start
-----------

.. toctree::
   :maxdepth: 2

   quickstart

Commands
--------

.. toctree::
   :maxdepth: 2

   commands

Configuration
-------------

.. toctree::
   :maxdepth: 2

   scrap_toml

Junkyard (Library Index)
------------------------

.. toctree::
   :maxdepth: 2

   junkyard
