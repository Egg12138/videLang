# VibeLang Roadmap

## Overview
VibeLang is a pure language implementation generated entirely by AI through video coding sessions. This roadmap outlines the evolution from the current SimpleLang C-dependent implementation to a standalone language.

## Phase 1: Remove C Code Dependency
### Goals
- Eliminate source-to-C transformation
- Create a self-contained language runtime
- Maintain all current language features

### Tasks
1. **Remove C Code Generation**
   - [ ] Remove `src/c_code_gen.rs`
   - [ ] Update main compilation pipeline
   - [ ] Remove `-c` CLI option

2. **Implement Direct Execution Engine**
   - [ ] Create interpreter-based execution
   - [ ] Implement bytecode generation (optional)
   - [ ] Add runtime environment

3. **Update Build System**
   - [ ] Remove C compilation dependencies
   - [ ] Update CLI to execute programs directly
   - [ ] Update documentation

## Phase 2: Rebrand to VibeLang
### Goals
- Rename all components from SimpleLang to VibeLang
- Update branding and documentation
- Maintain backward compatibility where possible

### Tasks
1. **Codebase Renaming**
   - [ ] Update project name in Cargo.toml
   - [ ] Rename all references from "simplelang" to "vibelang"
   - [ ] Update file extensions from `.sl` to `.vl`
   - [ ] Update CLI binary name

2. **Documentation Update**
   - [ ] Update README.md
   - [ ] Update CLAUDE.md
   - [ ] Create VibeLang language specification
   - [ ] Update all code comments

3. **Branding**
   - [ ] Design VibeLang logo/concept
   - [ ] Create VibeLang website content
   - [ ] Update repository description

## Phase 3: Language Enhancements
### Goals
- Add unique VibeLang features
- Improve developer experience
- Create standard library

### Tasks
1. **Core Language Features**
   - [ ] Add pattern matching
   - [ ] Implement structs/enums
   - [ ] Add modules/namespaces
   - [ ] Implement error handling

2. **Standard Library**
   - [ ] Create core library
   - [ ] Add collection types
   - [ ] Implement I/O operations
   - [ ] Add concurrency primitives

3. **Tooling**
   - [ ] Package manager
   - [ ] Language server
   - [ ] Formatter
   - [ ] Debugger

## Current Status
- [x] Basic lexer and parser
- [x] Type checker
- [x] C code generation (to be removed)
- [ ] Direct execution engine
- [ ] VibeLang branding

## Notes
- This is a pure AI-generated language implementation
- All development is done through video coding sessions
- The language emphasizes simplicity and learning
- Goal: Create a fun, educational programming language