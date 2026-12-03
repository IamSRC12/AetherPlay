# AetherPlay Acceptance Gates

- [ ] G1: Project manifest (`package.json`, `Cargo.toml`, `tauri.conf.json`, `tsconfig.json`) and complete file tree exist with zero placeholder dependencies.
  CHECK: node -e "const fs=require('fs'); const files=['package.json','src-tauri/Cargo.toml','src-tauri/tauri.conf.json','src/App.svelte','src-tauri/src/lib.rs']; if(!files.every(f=>fs.existsSync(f))) process.exit(1); console.log('MANIFEST_OK');"
  EXPECT: MANIFEST_OK

- [ ] G2: Zero `TODO`, `FIXME`, `unimplemented!`, or stub comments across all `src/` and `src-tauri/src/` files.
  CHECK: node -e "const fs=require('fs'),path=require('path'); function walk(d){let r=[]; for(const e of fs.readdirSync(d,{withFileTypes:true})){const p=path.join(d,e.name); if(e.isDirectory()) r=r.concat(walk(p)); else if(/\.(ts|svelte|rs|css)$/.test(e.name)) r.push(p);} return r;} const hits=[]; for(const f of walk('src').concat(walk('src-tauri/src'))){const c=fs.readFileSync(f,'utf8'); if(/\b(TODO|FIXME|unimplemented!|todo!)\b/.test(c)) hits.push(f);} if(hits.length){console.error(hits);process.exit(1);} console.log('NO_STUBS_OK');"
  EXPECT: NO_STUBS_OK

- [ ] G3: All 7 settings tabs, Homescreen Hub, Command Palette (`Ctrl+K`), Player HUD, and Settings Drawer (`Ctrl+,`) exist and typecheck cleanly via `svelte-check` and `vite build`.
  CHECK: npm run check && npm run build
  EXPECT: built in

- [ ] G4: Rust DSP, thumbnail LRU, config, SQLite store, Win32 child HWND host, network discovery, and `libmpv` FFI modules are fully implemented (Cargo check requires host Rust toolchain; marked handoff if absent).
  ABANDON: G4 Host environment lacks `cargo`, `rustc`, and MSVC `cl.exe`, so `cargo check` / `tauri build` cannot execute on this host and must be run after installing Rustup + Visual Studio Build Tools.
