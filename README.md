# Suspect Launcher (`v3.2.0`) — Dual-Engine Rust Desktop Launcher

**Suspect-Launcher** (`DKSus17/Suspect` **v3.2.0**) is an open-source **Rust** x64 desktop launcher that switches seamlessly between **Suspect Classic** (NVIDIA-tuned) and **Suspect Native** (NVIDIA, AMD, and Intel compatible) without reinstalling user-supplied game files.

<img width="1600" height="1001" alt="images1" src="https://github.com/user-attachments/assets/22a2554c-0c98-43d1-965a-54e47e192c55" />
<img width="1600" height="1001" alt="images3" src="https://github.com/user-attachments/assets/6fe71f60-b608-468d-80b3-a41be62a9d26" />

## Dual Engines, Frame Generation & Mods UI

- **Classic & Native Engine Toggle**: Switch runtimes from the main Play card while keeping Graphics, Ray Tracing, Ultrawide (`v3.1.1+`), and Controller settings preserved per profile.
- **Expanded Frame Generation (`v3.2.0`)**: Fine-grained DLSS Super Resolution, Frame Generation, and Reflex pacing controls alongside shadow stability fixes in Suspect Native.
- **Streamlined Mods Page**: Manage active addons, launch arguments, and verified `SHA256SUMS.txt` manifests directly inside one modern frosted-glass desktop UI (no game files bundled).
<img width="1600" height="1001" alt="images2" src="https://github.com/user-attachments/assets/5abf57e7-bb8d-4e49-a6c9-3269a0a781af" />

## Rust Engine Profile Validator

Requires **Cargo / Rust 1.80+**:

```bash
cargo run -- --engine native --gpu rtx4080 --frame-gen on --ultrawide
```
  <img width="1600" height="1001" alt="images4" src="https://github.com/user-attachments/assets/e92be432-e30f-4daf-91dc-10a0329a8199" />
