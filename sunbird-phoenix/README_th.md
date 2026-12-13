# Discord Quest Claimer สำหรับ Sunbird (Discord Phoenix / Rust)

Language : [🇺🇸 English](README.md) | [🇹🇭 ไทย](README_th.md)

ปลั๊กอิน **quest-claim** คือ `discord-questclaim.js` v6.10 ที่พอร์ตมาเป็นปลั๊กอิน Rust (WebAssembly) สำหรับ **[Sunbird](https://github.com/sunbird-tools/sunbird)** ซึ่งเป็น client mod ของ **Discord Phoenix** (Discord ตัวใหม่ที่เขียนใหม่ด้วย Rust)

Discord Phoenix ไม่ได้ใช้ Electron แล้ว จึงไม่มี Developer Console (`Ctrl+Shift+I`) และไม่มี webpack ให้วางสคริปต์ JavaScript แบบเดิม ปลั๊กอินนี้จึงทำงานผ่าน API ปลั๊กอินของ Sunbird แทน

> [!CAUTION]
> การทำเควสอัตโนมัติผิดเงื่อนไขการให้บริการ (ToS) ของ Discord และ Discord กำลังไล่ตรวจจับอยู่ (ดู [README หลัก](../README_th.md)) บัญชีของคุณอาจถูกจำกัดสิทธิ์เควสหรือถูกดำเนินการอื่น **ใช้ด้วยความเสี่ยงของคุณเอง** แนะนำให้ใช้กับบัญชีสำรอง

---

## 📦 ไฟล์ในโฟลเดอร์นี้

| ไฟล์ | คืออะไร |
| --- | --- |
| [`quest-claim.wasm`](quest-claim.wasm) | ปลั๊กอินที่บิลด์แล้ว พร้อมติดตั้งใน Sunbird |
| [`quest-claim/src/lib.rs`](quest-claim/src/lib.rs) | ซอร์สโค้ด Rust |
| [`quest-claim/Cargo.toml`](quest-claim/Cargo.toml) | ไฟล์ crate สำหรับใส่ใน workspace `plugins/` ของ Sunbird |
| [`build-windows.ps1`](build-windows.ps1) | สคริปต์บิลด์บน Windows (และติดตั้งเข้า Discord ที่เปิดอยู่ได้ทันที) |

---

## 🌟 ฟีเจอร์

* **ทำเควสได้ทุกประเภทเหมือนสคริปต์เดิม**
  * 📺 `WATCH_VIDEO` / `WATCH_VIDEO_ON_MOBILE`: ส่ง `video-progress` ทีละ 15 วินาที ทุก 10 วินาที พร้อม jitter แบบสุ่ม
  * 🎮 `PLAY_ON_DESKTOP`: ส่ง heartbeat ไปที่ `/quests/{id}/heartbeat` ด้วย `application_id` ของเกม ทุก 20 วินาที ไม่ต้องติดตั้งเกม
  * 🎥 `STREAM_ON_DESKTOP`: ส่ง heartbeat ด้วย `stream_key` จากช่อง DM
  * 🧩 `PLAY_ACTIVITY`: ส่ง heartbeat ด้วย `stream_key` จาก DM ช่องแรก ถ้าไม่มีจะใช้ห้องเสียงในเซิร์ฟเวอร์แทน
* **รับเควสใหม่ได้จากในหน้าต่างเลย:** มีช่องติ๊กทีละเควสและ Select All กดรับแล้วปลั๊กอินจะรับให้ทีละอัน เว้นช่วงกันโดน rate limit
* **หน้าต่างควบคุม:** แสดงเกมที่กำลังทำ, progress ที่อัปเดตทุกวินาที, เวลาที่เหลือ และแถบ progress พร้อมรายการเควส **ทั้งหมด** และสถานะของแต่ละอัน (⏳ กำลังทำ / ✅ เสร็จแล้ว รอกดรับรางวัล / 🎁 รับรางวัลแล้ว / ⌛ หมดอายุ)
* **กันค้าง:** ถ้า server ไม่นับเวลาเลย (progress ค้างที่ 0 เกิน 4 รอบ ประมาณ 1.5 นาที) หรือหา Application ID ของเกมไม่เจอ จะข้ามเควสนั้นไปก่อน แล้วลองใหม่ใน 5 นาที
* **โหมด Real activity only:** ไม่ส่ง heartbeat เอง แค่รอ progress จากเกมหรือสตรีมที่คุณเปิดอยู่จริง (แทนโหมด Vesktop ของสคริปต์เดิม)
* **Diagnostics:** เขียนข้อมูลไคลเอนต์ บัญชี และเควสทั้งหมดลง log พร้อมคัดลอกไว้ในคลิปบอร์ด (แทน `nam.debugVesktop()`)
* **แจ้งเตือน** เมื่อทำเควสเสร็จ และเมื่อทำครบทุกเควส

---

## 🛠️ สิ่งที่ต้องมี

1. **Discord Phoenix:** Discord ตัวใหม่ที่เขียนด้วย Rust ตอนนี้เปิดให้สมาชิก Nitro ใช้แบบ early access ใน **Settings → Phoenix**
2. **Sunbird:** ติดตั้งได้จาก [sunbird.tools](https://sunbird.tools/) หรือ [GitHub ของ Sunbird](https://github.com/sunbird-tools/sunbird) มีทั้ง Windows, macOS, Linux, Android และ iOS ต้องเปิด Discord **ผ่าน Sunbird** ทุกครั้ง ปลั๊กอินถึงจะโหลด

> ปลั๊กอินนี้ทดสอบจริงบน **Windows (Desktop Phoenix)** แล้ว บนมือถือ API ส่วนใหญ่ใช้ได้เหมือนกัน แต่ยังไม่ได้ทดสอบ

---

## 📥 วิธีติดตั้ง

### วิธีที่ 1: ติดตั้งจากไฟล์ (แนะนำ)

1. ดาวน์โหลด [`quest-claim.wasm`](https://github.com/Nattapat2871/discord-questclaim/raw/main/sunbird-phoenix/quest-claim.wasm)
2. เปิด Discord ผ่าน **Sunbird**
3. ไปที่ **Settings (⚙️) → Sunbird**
4. เลือก **Install from file** แล้วเลือกไฟล์ `quest-claim.wasm`
5. เปิดสวิตช์ของปลั๊กอิน **quest-claim** (ปลั๊กอินถูกตั้งให้ **ปิดไว้ก่อน**) Sunbird จะขึ้นคำเตือนเรื่อง ToS มาให้กดยอมรับ

### วิธีที่ 2: วางไฟล์ลงโฟลเดอร์ plugins (Windows)

1. ปิด Discord
2. คัดลอก `quest-claim.wasm` ไปไว้ที่:
   ```
   %LOCALAPPDATA%\Discord\phoenix\sunbird\plugins\
   ```
3. เปิด Discord ผ่าน Sunbird แล้วเปิดปลั๊กอินใน **Settings → Sunbird**

### อัปเดตเวอร์ชัน

ติดตั้งไฟล์ใหม่ทับด้วยวิธีเดิมได้เลย ถ้าไอคอนบางจุดไม่ขึ้น ให้รีสตาร์ท Discord หนึ่งครั้ง

---

## 🚀 วิธีใช้งาน

### 1. รับเควส

ทำได้สองแบบ:
* ไปที่ **Discover → Quests** ใน Discord แล้วกด **Accept Quest** เอง หรือ
* เปิดหน้าต่าง Quest Claim (ดูข้อ 2) แล้วติ๊กเควสที่ยังไม่ได้รับ หรือติ๊ก **Select All Quests** แล้วกด **Accept Selected**

### 2. เปิดหน้าต่างควบคุม

กดที่ใดที่หนึ่งต่อไปนี้:

| ตำแหน่ง | หน้าตา |
| --- | --- |
| **แถบเซิร์ฟเวอร์ด้านซ้าย** (ใต้ปุ่มของปลั๊กอินอื่น เช่น Read All) | ปุ่ม **Quest Claim** |
| **แถวบัญชีด้านล่างซ้าย** ข้างปุ่มไมค์ | ไอคอนรายการ (อาจต้องรีสตาร์ท Discord ก่อนครั้งแรก) |
| **แถบหัวของช่องแชท** ข้างปุ่มรายชื่อสมาชิก | ไอคอนรายการ (ขึ้นเฉพาะช่องที่มีรายชื่อสมาชิก) |
| **คีย์ลัด** | `Ctrl + Shift + Q` |
| **Settings → Sunbird → quest-claim** | ปุ่ม **Open quest list** |

> Sunbird ไม่มีจุดให้ปลั๊กอินวางปุ่มบนแถบหัวหน้าต่าง (ข้างปุ่ม Inbox) และไม่มีหน้าต่างลอยมุมขวาล่างแบบสคริปต์เดิม ปลั๊กอินจึงใช้หน้าต่าง (dialog) แทน

### 3. หน้าต่าง Discord-QuestClaim

```
┌───────────────────────────────────────────────────────┐
│ Discord-QuestClaim                                  ✕ │
│ By Nattapat2871 · Ctrl+Shift+Q                        │
│                                                       │
│ Doing Quest: ARK: Survival Ascended                   │  ← เกม/เควสที่กำลังทำ
│ Progress: 648/900s (Left: 04:12)                      │  ← อัปเดตทุกวินาที
│ ███████████████████████████░░░░░░░░░                  │
│ Quests (69 total, 0 not accepted)                     │
│ [🎮] ARK / ARK: Survival Ascended  ⏳ 618/900s        │
│ [📺] Discord / Crossfire           ⏳ 0/121s          │
│ [🎮] Marvel Rivals / S11.5 Play    ✅ Completed...    │
│ [📺] Discord / MONOPOLY GO!        🎁 Claimed         │
│ ...                                                   │
│ [ Stop ] [ Refresh ] [ Diagnostics ] [ GitHub ] [Close]│  ← ค้างอยู่ด้านล่างตลอด
└───────────────────────────────────────────────────────┘
```

| ปุ่ม | ทำอะไร |
| --- | --- |
| **Start / Stop** | เริ่มหรือหยุดทำเควส (แทน `nam.close()`) พอกด Start ใหม่ จะทำต่อจากยอดที่ server บันทึกไว้ |
| **Accept Selected** | รับเควสที่ติ๊กไว้ (ปุ่มนี้ขึ้นเฉพาะตอนมีเควสที่ยังไม่ได้รับ) |
| **Refresh** | โหลดรายการเควสใหม่ ตัวเลขในรายการจะอัปเดตตอนกดปุ่มนี้ ส่วนสถานะด้านบนอัปเดตเองทุกวินาที |
| **Diagnostics** | เขียนข้อมูลดีบักลง log และคัดลอกไว้ในคลิปบอร์ด |
| **GitHub** | เปิดหน้า repo นี้ |
| **Close** | ปิดหน้าต่าง ปลั๊กอินยังทำเควสต่อเบื้องหลัง |

### 4. รอให้เสร็จ แล้วกดรับรางวัลเอง

ปลั๊กอินทำเควสทีละอันเหมือนสคริปต์เดิม เควสเกมใช้เวลาประมาณ 15 นาทีต่ออัน (900 วินาที) เควสวิดีโอจะรอคิวต่อจากเควสข้างหน้า

เมื่อทำครบทุกเควส จะมีแจ้งเตือน "All quests finished!" แล้วปลั๊กอินจะหยุดเองหลัง 15 วินาที จากนั้นไปที่ **Discover → Quests** แล้ว **กดรับรางวัลเอง** (ปลั๊กอินไม่กดรับรางวัลให้)

---

## ⚙️ การตั้งค่า (Settings → Sunbird → quest-claim)

| ตั้งค่า | ค่าเริ่มต้น | คำอธิบาย |
| --- | --- | --- |
| **Start** | ปุ่ม | เริ่มทำเควส |
| **Stop** | ปุ่ม | หยุดทำเควส |
| **Open quest list** | ปุ่ม | เปิดหน้าต่างควบคุม |
| **Diagnostics** | ปุ่ม | เหมือนปุ่มในหน้าต่าง |
| **Start on launch** | เปิด | เริ่มทำเควสเองเมื่อเปิด Discord |
| **Real activity only** | ปิด | เควสเกมและสตรีมจะไม่ส่ง heartbeat เอง แต่รอ progress จากเกมหรือสตรีมที่คุณเปิดอยู่จริง (ต้องเปิด Activity Privacy → Share your detected activities ด้วย) ถ้าไม่มี progress เพิ่มประมาณ 2 นาที จะข้ามไปเควสถัดไป |
| **Notify** | เปิด | แจ้งเตือนเมื่อทำเควสเสร็จ |
| **Status panel** | ปิด | แสดงสถานะเหนือแถวบัญชีด้วย (บาง build ของ Discord วาดแผงนี้แบบไม่มีพื้นหลัง เลยปิดไว้เป็นค่าเริ่มต้น) |

---

## 🔁 เทียบกับสคริปต์ JS เดิม

| สคริปต์เดิม (`discord-questclaim.js`) | ปลั๊กอิน Sunbird |
| --- | --- |
| วางในคอนโซล `Ctrl+Shift+I` | ติดตั้งครั้งเดียว โหลดเองทุกครั้งที่เปิด Discord |
| การ์ดลอยมุมขวาล่าง | หน้าต่าง Discord-QuestClaim และปุ่มในแถบเซิร์ฟเวอร์ |
| `nam.close()` | ปุ่ม **Stop** |
| `nam.debugVesktop()` | ปุ่ม **Diagnostics** |
| แก้ `RunningGameStore` / `ApplicationStreamingStore` ให้ Discord ส่ง heartbeat เอง | ส่ง `/quests/{id}/heartbeat` เอง เพราะ Phoenix ไม่มี webpack store |
| โหมด Vesktop real activity | สวิตช์ **Real activity only** |
| เสียง "ติ๊ง" | แจ้งเตือนของระบบ (Phoenix ไม่มี Web Audio) |
| ลองเควสที่พังซ้ำทันที | พักเควสที่พังไว้ 5 นาทีก่อนลองใหม่ |

---

## 🧑‍💻 บิลด์จากซอร์สเอง

ปลั๊กอินเป็น crate Rust ที่บิลด์เป็น `wasm32-unknown-unknown` ด้วย SDK ของ Sunbird (`sunbird-sdk`) แล้วห่อเป็น WebAssembly component ด้วยเครื่องมือ `plugin-pack` ของ Sunbird

### สิ่งที่ต้องมี

* [Rust (rustup)](https://rustup.rs/): toolchain ที่ต้องใช้ (`nightly-2026-11-20`) จะติดตั้งเองตาม `rust-toolchain.toml` ของ Sunbird
* [Git](https://git-scm.com/)
* `wasm-opt` จาก [binaryen](https://github.com/WebAssembly/binaryen/releases)

### Linux / macOS

```bash
git clone --depth 1 https://github.com/sunbird-tools/sunbird.git
git clone https://github.com/Nattapat2871/discord-questclaim.git
cp -r discord-questclaim/sunbird-phoenix/quest-claim sunbird/plugins/quest-claim
cd sunbird
# เพิ่ม "quest-claim" ในรายการ members ของ plugins/Cargo.toml
sed -i 's/^  "questify",/  "quest-claim",\n  "questify",/' plugins/Cargo.toml
cargo run --release -p plugin-pack -- plugins/quest-claim --out out
# ได้ไฟล์ out/quest-claim.wasm
```

### Windows

ใช้สคริปต์ [`build-windows.ps1`](build-windows.ps1) ใน PowerShell:

```powershell
# บิลด์อย่างเดียว ได้ไฟล์ที่ %USERPROFILE%\sunbird-build\out\quest-claim.wasm
.\build-windows.ps1

# บิลด์แล้วติดตั้งเข้า Discord ที่เปิดผ่าน Sunbird อยู่ทันที (ไม่ต้องรีสตาร์ท)
.\build-windows.ps1 -Install
```

สคริปต์จะทำให้อัตโนมัติ: clone Sunbird, คัดลอกซอร์ส, เพิ่มเข้า workspace, ติดตั้ง toolchain แบบ GNU, ดาวน์โหลด `wasm-opt` แล้วบิลด์ ถ้าใส่ `-Install` จะส่งไฟล์เข้า Discord ผ่าน debug shell ของ Sunbird (`127.0.0.1:4242`)

> **ทำไมใช้ toolchain แบบ GNU:** toolchain แบบ MSVC ต้องมี `link.exe` จาก Visual Studio Build Tools ส่วนแบบ GNU ใช้ linker ที่มากับ Rust ได้เลย สคริปต์จะเอา `gcc` ของ MinGW/WinLibs ที่อาจติดตั้งอยู่ออกจาก PATH ชั่วคราวด้วย เพราะถ้าตัวนั้นเสีย (เช่น ไม่มี `collect2.exe`) จะทำให้บิลด์ล้ม

---

## ❓ คำถามที่พบบ่อย / แก้ปัญหา

**Q: ไม่เห็นปุ่ม Quest Claim**
A: เช็กใน **Settings → Sunbird** ว่าเปิดปลั๊กอิน quest-claim แล้ว และเปิด Discord ผ่าน Sunbird จริง ปุ่มในแถวบัญชีอาจต้องรีสตาร์ท Discord ก่อนครั้งแรก ส่วนปุ่มในแถบหัวขึ้นเฉพาะช่องแชทที่มีรายชื่อสมาชิก

**Q: กด Ctrl+Shift+Q แล้วไม่มีอะไรเกิดขึ้น**
A: คลิกที่หน้าต่าง Discord ก่อน แล้วกดอีกครั้ง หรือใช้ปุ่ม Quest Claim แทน

**Q: เควสเกมค้างที่ 0 แล้วขึ้นว่า Server rejected**
A: server ไม่นับ heartbeat ของเควสนั้น ปลั๊กอินจะพักเควสนั้นไว้ 5 นาทีแล้วลองใหม่ ถ้ายังไม่ได้ ให้เปิด **Real activity only** แล้วเปิดเกมจริง

**Q: เควสวิดีโอไม่เริ่มสักที**
A: ปลั๊กอินทำทีละเควส เควสวิดีโอจะรอเควสเกมข้างหน้าให้เสร็จก่อน (เควสเกมละประมาณ 15 นาที)

**Q: ทำเสร็จแล้วแต่ไม่ได้รางวัล**
A: ปลั๊กอินแค่ทำเควสให้เสร็จ คุณต้องไปกด **Claim** รางวัลเองในหน้า **Discover → Quests**

**Q: ดู log ได้ที่ไหน**
A: เปิด DevTools ของ Sunbird ด้วย `Ctrl+Shift+X` (macOS ใช้ `Cmd+Shift+X`) ข้อความของปลั๊กอินจะขึ้นต้นด้วย `[Discord-QuestClaim]` หรือกดปุ่ม **Diagnostics** เพื่อคัดลอกข้อมูลทั้งหมดไว้ในคลิปบอร์ด

**Q: จะโดนแบนไหม**
A: มีความเสี่ยง ปลั๊กอินส่ง heartbeat ไปที่ server ของ Discord โดยตรง และ Discord ตรวจจับการทำเควสอัตโนมัติอยู่ ใช้ด้วยความเสี่ยงของคุณเอง

---

**พัฒนาโดย [Nattapat2871](https://github.com/Nattapat2871)** · ปลั๊กอินนี้เป็นของ repo นี้ ไม่ใช่ปลั๊กอินทางการของ Sunbird
