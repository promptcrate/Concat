# Concat — Windows setup.exe via GitHub Actions (CI rasta)

Date: 2026-11-27. Tayyar kiya gaya — abhi run NAHI hua, kyunki is ke liye
Rehan ke GitHub account par fork + push chahiye (neeche Step 1).

## Seedhi baat

Windows exe is Linux VM se nahi banta — lekin Concat ke repo mein CI
pehle se bana hua hai. Tag push karte hi GitHub ka Windows runner
(Windows Server 2022, Rust 1.93.1) khud build karega, smoke-test karega
aur **draft release** mein `Concat-0.2.13-windows-x86_64-setup.exe`
(+ `.msi`) rakh dega. Signing certificate na ho to bhi build chalta hai
— exe unsigned bane ga, ye workflow mein likha hai ("No signing
certificate: the build is unsigned").

Verify kiya gaya (2026-11-27, repo files se):
- `.github/workflows/release.yml` — `v*` tag push par chalta hai; tag
  ka `src/Cargo.toml` version se match hona lazmi hai. Version abhi
  **0.2.13** hai, is liye tag `v0.2.13-capcut.1` chalega
  (`v0.2.13` ya `v0.2.13-*` dono allowed hain).
- `.github/workflows/build-app.yml` — Windows x86_64 job hai
  (`windows-2022`, `x86_64-pc-windows-msvc`); FFmpeg win64 + ONNX
  Runtime + LLVM khud install karta hai; `--version` / `--smoke`
  chalata hai; Inno Setup se `-setup.exe` aur WiX se `.msi` banata hai.
- Release **draft** banti hai — koi bhi cheez public nahi hoti jab tak
  Rehan khud Releases page se Publish na dabaye.
- Bonus: CI pehle poori test suite bhi chalata hai — is VM par OOM ki
  wajah se jo `concat` crate ke test (dock geometry, accent, 14 naye
  presets) execute nahi hue thay, wohi CI runner par chal jayenge.
- Rukawat: local clone ka remote abhi upstream hai
  (`https://github.com/jub0t/Concat`) — wahan push ka access Rehan ke
  paas nahi. Is liye pehle **apne GitHub account par fork** chahiye.

## Steps (sirf Rehan ka hissa)

```bash
# 1. GitHub par jub0t/Concat ko Fork karo (apne account par),
#    phir is VM / apne computer par:
cd ~/workspace/concat
git remote add fork https://github.com/promptcrate/Concat.git
#    (agar GitHub username promptcrate na ho to URL mein apna naam likho)

# 2. Redesign commit karo (changes abhi uncommitted hain:
#    14 naye caption presets + dock/prefs/theme ki 7 edited files)
git add -A
git commit -m "CapCut-style redesign: sky accent, CapCut proportions, 14 original caption templates"

# 3. Fork par push + tag (tag push hi CI trigger karta hai)
git push fork HEAD:capcut-redesign
git tag v0.2.13-capcut.1
git push fork v0.2.13-capcut.1
```

Phir GitHub par: fork ke **Actions** tab mein `Release` run dekho
(CI + Windows build mein waqt lag sakta hai — runner par poora build
hota hai), phir **Releases** mein draft kholo, `Concat-0.2.13-windows-
x86_64-setup.exe` download karo, aur jab theek lage to Publish dabao.

## Agar CI fail ho

- Sab se pehle Actions log mein dekho kaunsi job fail hui (engine/CI,
  Windows build, ya smoke test). Is VM par jo 4 environment fixes lage
  thay (libclang, ONNX Runtime, FFmpeg 9, Rust 1.93.1) — CI workflow
  un sab ko khud handle karta hai, dobara lagane ki zaroorat nahi.
- Agar naye preset/dock/accent test fail hon to wahi asal bug hoga
  (is VM par ye test kabhi execute hue hi nahi) — fail hone par log
  bhej do, fix kar dunga.

## Yaad rakhne wali baatein

- AGPL-3.0 licence aur `TRADEMARK.md` ka khayal rakhna — Concat ka
  naam/logo apne product jaisa use nahi karna.
- Ye build unsigned hoga (certificate nahi) — Windows par install
  karte waqt SmartScreen warning aa sakti hai.
- Windows machine wala rasta bhi abhi bhi valid hai (notes file mein
  hai: `CAPCUT-REDESIGN-NOTES.md`, "Windows exe next step") — CI sirf
  us ka asaan tareeqa hai, Windows machine ki zaroorat khatam kar deta hai.
