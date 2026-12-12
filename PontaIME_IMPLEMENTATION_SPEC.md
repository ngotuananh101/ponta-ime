# PontaIME — Báo cáo thiết kế và đặc tả triển khai cho Claude Code

**Phiên bản tài liệu:** 1.0 · 09/12/2026  
**Trạng thái:** đặc tả đề xuất, chưa có kết quả build/benchmark hoặc kiểm thử desktop được xác nhận  
**Đối tượng:** Claude Code (local Linux preferred) / coding agents / maintainer  
**Phạm vi:** xây dựng bộ gõ tiếng Việt độc lập bằng Rust, từ core đến Linux IBus; mở rộng nền tảng sau khi ổn định.

> Nhiệm vụ không phải port Bamboo, fork Ngó Sen, hay tạo wrapper quanh UniKey. Viết engine mới từ đầu. Không có AI trong sản phẩm. Ưu tiên bảo toàn nội dung người dùng hơn bất kỳ tối ưu hiệu năng hay chế độ tiện ích nào.

## 0. Hướng dẫn cho Claude Code

1. Đọc tài liệu này và `AGENTS.md` từ đầu đến cuối. Kiểm tra repository, branch, license, file hướng dẫn và mã nguồn hiện hữu trước khi sửa. Nếu repo trống, khởi tạo Cargo workspace; nếu có mã, không ghi đè hay xóa công việc đang tồn tại.
2. Thực hiện milestone M0–M1 trong lượt đầu, không triển khai UI, IBus, Fcitx5 hay tất cả milestone cùng lúc. Tạo code thật, test thật, tài liệu đặc tả và báo cáo kết quả; không chỉ mô tả kế hoạch.
3. Khóa các quyết định về ngữ nghĩa nhập liệu thành golden fixtures trước khi thực hiện M2. Những trường hợp chưa được đặc tả rõ phải ghi vào `docs/DECISIONS.md`; lựa chọn phương án bảo toàn phím gốc, không suy đoán ý định.
4. Từng milestone có acceptance gate; chỉ chuyển tiếp sau khi gate tương ứng đạt hoặc ghi blocker rõ ràng. Không dùng test bị ignore, assertion yếu, dữ liệu giả mạo hay benchmark không chạy để tuyên bố hoàn thành.
5. Không cần quyền truy cập máy người dùng, secret, bàn phím toàn hệ thống hoặc dịch vụ bên ngoài. Cloud container không thay thế bài kiểm thử tương tác trên GNOME Wayland, X11 hoặc ứng dụng thật.

## 1. Bối cảnh và bài toán

IBus Bamboo là bộ gõ tiếng Việt trên Linux, Ngó Sen là một giải pháp khác đang được người dùng sử dụng. Người dùng gặp tình trạng mất chữ không thường xuyên. Ngó Sen đã ghi nhận các nhóm lỗi liên quan đến gõ nhanh, Backspace/Commit, dữ liệu surrounding text đến trễ, chuyển focus và hành vi riêng của framework/compositor [R1]. Đây là các trường hợp tham chiếu để thiết kế regression test, không phải chẩn đoán đã xác nhận cho máy người dùng.

Bộ gõ mới cần xử lý hai bài toán độc lập:

- **Core correctness:** đầu vào, dấu thanh, cấu trúc âm tiết, Unicode, phím điều khiển, hoàn tác và bảo toàn trạng thái.
- **Delivery correctness:** giao tiếp với ứng dụng qua IBus và hệ điều hành; không xóa nhầm, không nhân đôi, không đưa thao tác cũ sang context mới.

Rust giúp kiểm soát bộ nhớ, kiểu dữ liệu và ownership; không tự tạo tính nguyên tử cho một chuỗi tín hiệu IPC. Framework hoặc ứng dụng có thể không xác nhận việc thực thi thao tác. Không cam kết non-preedit an toàn tuyệt đối trên mọi ứng dụng.

## 2. Yêu cầu sản phẩm

### 2.1. Bắt buộc (P0)

- Core tự phát triển 100% bằng safe Rust, không phụ thuộc thuật toán của Bamboo Core, UniKey, Ngó Sen hay engine tiếng Việt có sẵn. Chỉ dùng thư viện Unicode/tiện ích tổng quát khi cần.
- Telex và VNI; chữ hoa/thường, dấu phụ, dấu thanh, đặt dấu trước/sau âm cuối, gõ tự do; hai quy ước đặt dấu `hóa/hoá`, `hòa/hoà`, `thủy/thuỷ`.
- Kiểm tra cấu trúc âm tiết theo bảng quy tắc, không dùng mô hình, không tra từ để suy đoán. Bật/tắt kiểm tra cấu trúc. Âm tiết lạ/không hợp lệ phải có phương án bảo toàn phím gốc được đặc tả.
- Chuyển Anh/Việt; Undo, Backspace, restore raw input với ngữ nghĩa độc lập; xử lý punctuation, phím tắt và ranh giới commit.
- Unicode NFC mặc định cho phần văn bản do engine tạo; nhận đầu vào NFC/NFD, không normalize toàn bộ tài liệu hoặc vùng ngoài quyền quản lý.
- Core deterministic, không IPC, OS, mạng, GTK, async runtime, clock hay random state ảnh hưởng kết quả. Có CLI để kiểm thử độc lập.
- Linux IBus: preedit, commit, focus lifecycle, context isolation, password/sensitive fields, cài và gỡ an toàn.
- Non-preedit: mục tiêu bắt buộc của 1.0, opt-in và theo profile đã kiểm chứng; fallback có kiểm soát, không bật rộng trước gate tương thích.
- Hoạt động offline, không thu thập nội dung gõ, không cần quyền root lúc chạy, kiểm thử và CI có thể tái lập.

### 2.2. Nên có (P1, sau core/runtime ổn định)

- VIQR, kiểu gõ tùy chỉnh theo schema kiểm tra xung đột, macro chính xác theo khóa do người dùng tự khai báo.
- Cấu hình theo ứng dụng/context, phím tắt, import/export JSON có version, GTK4/Libadwaita nếu phù hợp desktop, chế độ Developer Mode theo quy tắc cố định hoặc lựa chọn thủ công.
- Developer Mode ưu tiên bật tiếng Anh bằng phím tắt/profile; bảo vệ URL, email, đường dẫn, mã lệnh chỉ bằng nhận diện cú pháp chắc chắn. Không cam kết phát hiện mọi chuỗi từ khi mới gõ ký tự đầu.
- Đóng gói DEB/RPM/AUR theo nhu cầu, công cụ chẩn đoán không thu thập nội dung, kiểm tra X11 và nhiều nhóm ứng dụng Linux.

### 2.3. Sau 1.0 (P2)

- Fcitx5, Windows TSF, macOS InputMethodKit, WASM/C ABI; mỗi nền tảng có adapter riêng. Không hứa thuần Rust ở biên ABI bắt buộc của mọi nền tảng; core vẫn thuần Rust.
- Bảng mã cũ chỉ khi có nhu cầu cụ thể. Không làm chậm đường phát hành Linux vì các tính năng này.

### 2.4. Cấm tuyệt đối trong sản phẩm

AI, LLM, ML, inference, embeddings, đoán dấu/đoán từ, gợi ý từ, autocomplete, tự sửa theo ngữ cảnh, nhận diện ngôn ngữ bằng mô hình, học lịch sử cá nhân, AI/cloud API, tải mô hình, telemetry, analytics, gửi nội dung gõ, nhật ký văn bản thực tế, quảng cáo. Không có cả module tùy chọn, placeholder hoặc feature flag cho các chức năng này. Công cụ Claude Code được dùng để phát triển mã, không phải dependency hoặc tính năng của bộ gõ.

## 3. Quyết định kiến trúc và giấy phép

Thiết kế greenfield, không dịch hoặc sao chép source GPL của IBus Bamboo/Ngó Sen/UniKey. Có thể đọc tài liệu công khai và so sánh hành vi từ đầu vào/đầu ra theo điều kiện sử dụng; không nhập mã, bảng quy tắc hoặc corpus nếu không rõ nguồn/giấy phép. Viết test độc lập; lưu provenance của dữ liệu. MIT là đề xuất cho repo mới (Apache-2.0 cũng phù hợp); nếu repo đã có license thì giữ nguyên, ghi lại quyết định, không tự ý đổi license hoặc công bố release trước khi maintainer xác nhận. Đây không phải kết luận pháp lý cho mọi dependency.

Các crate độc lập, dependency một chiều. Core không biết UI, backend hay transport. Runtime không gọi OS trực tiếp; nó điều phối interface port. Settings chạy process riêng, daemon không phụ thuộc GTK4. Không bắt buộc Rust nightly; chọn stable và pin MSRV/toolchain đã build được trong M0; Cargo.lock được commit cho workspace sản phẩm. Không dùng `latest` không khóa trong CI.

```mermaid
flowchart TD
  A[IBus adapter - Linux] --> B[Runtime: input context / ordered events]
  C[CLI / mock client] --> B
  D[Future Fcitx5 / TSF / IMK] -.-> B
  B --> E[Pure Rust core]
  E --> F[Input method / composition / syllable / tone / Unicode]
  B --> G[Edit planner + delivery state machine]
  G --> H[Adapter delivery port]
  I[Settings / versioned config] --> B
  J[Golden tests / fuzz / fake transport] --> E
  J --> G
```

### 3.1. Cấu trúc repo mục tiêu

```text
ponta-ime/
  AGENTS.md
  PontaIME_IMPLEMENTATION_SPEC.md
  Cargo.toml
  Cargo.lock
  rust-toolchain.toml
  README.md
  crates/
    ponta-core/src/
      lib.rs
      engine.rs
      event.rs
      state.rs
      composition.rs
      transform.rs
      orthography.rs
      syllable.rs
      tone.rs
      unicode.rs
      history.rs
      methods/{mod.rs,telex.rs,vni.rs,viqr.rs,custom.rs}
    ponta-cli/src/main.rs
    ponta-runtime/src/
      lib.rs
      context.rs
      planner.rs
      coordinator.rs
      delivery.rs
      mock.rs
    ponta-config/src/
      lib.rs
      schema.rs
      migration.rs
    ponta-ibus/src/
      main.rs
      bus.rs
      factory.rs
      engine.rs
      wire.rs
    ponta-settings/             # M8; optional package/feature
  tests/fixtures/{golden,corpus,regression}/
  fuzz/
  benches/
  data/                        # licensed/provenance-recorded resources
  docs/
    ENGINE_SPEC.md
    ORTHOGRAPHY.md
    INPUT_METHODS.md
    DELIVERY_SPEC.md
    DECISIONS.md
    TESTING.md
    COMPATIBILITY.md
    ROADMAP.md
    STATUS.md
  packaging/{debian,rpm,arch}/
  scripts/
  .github/workflows/ci.yml
```

Tạo crate theo milestone, không thêm stub rỗng hàng loạt chỉ để giống cây thư mục. Đặt integration test đúng vị trí Cargo có thể khám phá (ví dụ `crates/ponta-core/tests/`, hoặc workspace test crate) và dùng `tests/fixtures/` cho dữ liệu dùng chung. Kiểm tra CI thực sự chạy các test đó.

### 3.2. Thư viện đề xuất (không bắt buộc nếu không cần)

| Phạm vi | Dependency | Ghi chú |
|---|---|---|
| Core | `unicode-normalization`, `unicode-segmentation` | NFC/NFD, ranh giới grapheme; xem [R2][R3]. Có thể dùng bảng Unicode riêng cho tiếng Việt nếu đủ test. |
| CLI | `clap`, `serde_json` | Có thể bắt đầu với std nếu đơn giản hơn. |
| Runtime/config | `serde`, `serde_json`, `thiserror`, `tracing` | Log chỉ metadata được phép. |
| IBus | `zbus`, `zvariant` | Kiểm chứng khả năng kết nối đúng IBus bus/address, wire types, API tương ứng phiên bản pin; không giả định session D-Bus thay thế IBus bus. |
| X11 (sau) | `x11rb` | Chỉ adapter tùy chọn nếu cần và đã kiểm chứng. |
| UI (sau) | `gtk4`, `libadwaita` | Không link vào core/daemon. |
| Dev/test | `proptest`, `criterion`, `cargo-fuzz` | Không là dependency runtime; fuzz có toolchain riêng nếu cần. |

M0 ghi danh sách phiên bản đã giải được, license/MSRV, lý do từng dependency và kiểm tra build. Không thêm async runtime vào core; runtime chỉ dùng khi có lý do ở adapter. Không thêm network client.

## 4. Đặc tả lõi tiếng Việt

### 4.1. Biểu diễn dữ liệu

Biểu diễn nguyên âm gốc (a,e,i,o,u,y), dấu phụ (none, breve, circumflex, horn) và dấu thanh (ngang/none, sắc, huyền, hỏi, ngã, nặng). Dấu thanh là một thuộc tính của âm tiết; renderer gắn vào đúng một vị trí. Tránh lưu hai nguồn tone độc lập dễ lệch nhau. `đ/Đ` biểu diễn độc lập; không xem `đ` là nguyên âm. Phân biệt uppercase từng ký tự, không lowercase rồi phục hồi bằng đoán.

Tổ hợp dấu phụ hợp lệ: a → a/ă/â; e → e/ê; o → o/ô/ơ; u → u/ư; i/y giữ nguyên. Tất cả tổ hợp dấu thanh/chữ hoa hợp lệ về Unicode phải round-trip được; phân biệt hợp lệ Unicode với hợp lệ ngữ âm tiếng Việt. Giữ nguyên dữ liệu không nhận diện được; không âm thầm loại combining marks, emoji, ký tự ngoài Latin.

`Syllable` chứa onset, âm đệm, nucleus, coda (có thể có âm cuối bán nguyên âm), tone và mapping tới các glyph. Dùng kiểu/enum hoặc bảng nhỏ thay vì regex chồng chéo. Khi đang gõ dở, phân biệt `PrefixPossible`, `CompleteValid`, `Invalid` để không loại bỏ âm tiết hợp lệ chưa gõ xong. Với `gi`, `qu`, phải xử lý trường hợp `i/u` đóng vai trò âm đầu/âm đệm và trường hợp `gi` có nguyên âm duy nhất (`gì`). Không đoán từ có nghĩa.

### 4.2. Rule-based state machine + replay

State chứa: `raw_events` (phím văn bản đã chấp nhận trong composition), trạng thái ký tự có cấu trúc, `rendered`, options snapshot, lịch sử hiệu lực của thao tác, revision. Chỉ giữ composition hiện tại và phần history giới hạn trong bộ nhớ; không ghi vào đĩa. Không lấy raw text ngoài vùng này làm dữ liệu huấn luyện/log.

Mỗi sự kiện: phân loại → input method giải mã command → áp dụng transformation nếu hợp lệ → phân tích cấu trúc âm tiết → xác định vị trí tone → render Unicode → tạo transition bất biến theo revision. Giai đoạn đầu ưu tiên replay/engine tham chiếu dễ kiểm chứng; có thể cache/incremental sau khi có benchmark và chứng minh kết quả giống nhau. Cùng config + event stream phải ra cùng output và decisions; không phụ thuộc tốc độ gõ.

### 4.3. Hợp đồng API (minh họa; Claude Code chốt API trong M0)

```rust
#![forbid(unsafe_code)]

pub enum Event {
    Text(char),
    Backspace,
    Undo,
    RestoreRaw,
    Commit,
    Cancel,
    // Mode changes and focus/selection are explicit runtime events.
}

pub enum Decision {
    Consumed,
    PassThrough,
}

pub struct Transition {
    pub previous_revision: u64,
    pub revision: u64,
    pub previous_composition: String,
    pub composition: String,
    pub committed: Option<String>,
    pub decision: Decision,
}

pub struct Engine { /* private state */ }
// fn new(options: Options) -> Self
// fn handle(&mut self, event: Event) -> Result<Transition, CoreError>
// fn snapshot(&self) -> Snapshot
```

Core trả về trạng thái mong muốn, không trả lệnh Backspace hệ điều hành. Revision tăng đơn điệu cho event được xử lý (đặc tả cả no-op); reset tạo epoch mới ở runtime, không reuse transaction ID. `PassThrough` không đồng nghĩa với bỏ phím: nếu cần commit composition trước phím ranh giới, transition mô tả commit và trả phím về app **đúng một lần** theo thứ tự. Không vừa commit ký tự ranh giới vừa pass-through ký tự đó. Validate event trước mutation; lỗi core phải có hành vi fail-safe và báo lỗi kiểu dữ liệu, không panic trong hot path.

### 4.4. Mapping kiểu gõ

| Hành động | Telex | VNI | VIQR (P1) |
|---|---|---|---|
| Sắc | s | 1 | ' |
| Huyền | f | 2 | ` |
| Hỏi | r | 3 | ? |
| Ngã | x | 4 | ~ |
| Nặng | j | 5 | . |
| Mũ | aa, ee, oo | 6 | ^ |
| Móc | ow, uw, uow | 7 | + |
| Trăng | aw | 8 | ( |
| đ | dd | d9 | dd (chốt spec) |
| Bỏ dấu | z | 0 | chốt spec ở P1 |

Mapping là command theo context, không `replace` toàn chuỗi. `w` đơn lẻ mặc định là literal; hỗ trợ biến thể Telex-W chỉ nếu tùy chọn explicit. Các phím điều khiển không có mục tiêu hợp lệ là literal. Dấu trước/sau âm cuối phải quy về đúng trạng thái; quy tắc `ươ` cần xử lý cả `uow` và chuỗi `uwow`, không tạo dấu móc trên nguyên âm không hợp lệ. `dd` chỉ transform nếu target d phù hợp; nếu không, giữ ký tự.

Chốt semantics lặp phím trước khi M2: đề xuất lặp tone đang hoạt động sẽ hủy tone và giữ phím lặp dạng literal (ví dụ `ass` → `as`); lần lặp dấu phụ tương tự (`aaa` → `aa`). Với VNI, `a11` → `a1`. Không tự động làm mất phím điều khiển khi không áp dụng được. `z/0` đề xuất xóa toàn bộ dấu thanh/dấu phụ và phục hồi đ→d khi có dấu; nếu không có dấu thì literal. Đây là lựa chọn sản phẩm đề xuất, không phải tuyên bố các bộ gõ khác có hành vi giống hệt. Ghi rõ các tình huống nhiều transformation, dấu trùng, chữ kéo dài, thay tone khác, undo sau escape.

### 4.5. Quy tắc dấu thanh

Cần có bảng dữ liệu độc lập với input method, gồm onset (b, c, ch, d, đ, g, gh, gi, h, k, kh, l, m, n, ng, ngh, nh, p, ph, q/qu, r, s, t, th, tr, v, x và onset rỗng), nucleus/coda hợp lệ và quy tắc tổ hợp. Danh sách này chỉ là điểm khởi đầu, không phải bảng đầy đủ về orthography. Phân biệt cấu trúc và từ điển; không loại tên riêng hoặc từ mới chỉ vì thiếu từ điển.

- Ưu tiên nucleus theo phân tích âm tiết: `iê/yê/uô/ươ` thường đặt dấu ở ký tự thứ hai; `ia/ua/ưa` không âm cuối thường đặt dấu ở ký tự thứ nhất; trường hợp `gi/qu` phải phân tích riêng.
- Hai quy ước đặt dấu với các cụm mở `oa`, `oe`, `uy`: chế độ A `hòa, khỏe, thủy`; chế độ B `hoà, khoẻ, thuỷ`. Với các âm tiết có âm cuối cần bảng tương ứng (`hoàn`, `quýt`). Không gọi một quy ước duy nhất là chính xác tuyệt đối; tham khảo [R4]. Default đề xuất A, cho phép đổi trong config.
- Khi người dùng thêm/bớt ký tự, tái phân tích và di chuyển tone hợp lệ, không mất dấu hay thêm một tone thứ hai. Cần có test dấu trước coda, dấu sau coda, xóa coda và chuỗi dở dang.
- Âm tiết kết thúc bằng p/t/c/ch trong chính tả nghiêm thường chỉ sắc hoặc nặng. Không áp luật hoàn chỉnh quá sớm làm mất dữ liệu đang gõ. Tách `strict_structure` với `free_marking`; khi strict invalid ở boundary, giữ/restore raw theo policy; free marking vẫn không cho dấu phụ bất khả thi về Unicode.
- Không tự đổi `i/y`, `d/gi/r`, `s/x`, từ sai chính tả hay thêm dấu mà người dùng chưa gõ.

### 4.6. History, giới hạn và ranh giới

- `Backspace` mặc định xóa **một grapheme hiển thị trong composition**, không mặc định xóa một raw key. Cần mapping raw/semantic event để khi xóa glyph đã biến đổi, dấu không chuyển bất ngờ lên chữ khác. Ví dụ `as` → `á` → Backspace = rỗng. `Undo` riêng hoàn tác một thao tác semantic gần nhất, ví dụ `as` → `á` → Undo = `a`; `RestoreRaw` riêng trả `as` và đóng/đánh dấu literal composition theo spec. Kiểm thử cả thao tác tiếp theo; không replay thô vô điều kiện sau restore/undo.
- Không reset buffer âm thầm vì quá giới hạn history. Giới hạn ban đầu đề xuất 256 grapheme/1024 raw event mỗi composition (cấu hình compile-time hợp lý); khi chạm ngưỡng, tạo boundary rõ ràng, commit bảo toàn output theo policy và chuyển phần tiếp theo sang composition mới/literal. Test ngay dưới/bằng/trên ngưỡng; không xóa nội dung đã commit. Nếu transport đang không chắc trạng thái, runtime không tự commit lại.
- Space/punctuation, Enter/Tab, cursor movement, shortcut, selection/paste, mode change và focus change có policy riêng. Phím hệ thống/shortcut không được nuốt; Ctrl/Alt/Super không chuyển thành chữ, Shift giữ case. AltGr và dead keys cần kiểm thử, không coi mọi modifier là shortcut. Key release không xử lý text lần hai, key repeat là event hợp lệ riêng, synthetic events không được loop.
- Paste và nội dung có sẵn không bị engine rewrite. Chỉnh sửa lại từ trước đó/cứu dấu sau click nằm ngoài P0. Nếu không còn bằng chứng ownership, không sửa phần chữ trước con trỏ.
- `Cancel` là thao tác người dùng rõ ràng; không dùng cancel như cách xử lý chung cho lỗi. Chuyển focus/reset phải có contract preedit commit/cancel theo framework, không vứt phần input chưa giải quyết hoặc commit nó sang app mới.

## 5. Golden fixtures tối thiểu

Các ví dụ dưới đây là fixture bắt buộc cho cấu hình tiếng Việt mặc định/free marking phù hợp; M0 tạo JSON có `input_method`, `options`, `events`, `expected_steps`, `expected_final`, `expected_commit`, `expected_consumed` khi áp dụng. Test cả intermediate output, không chỉ kết quả cuối. Nếu một quy tắc đề xuất cần thay đổi, sửa đặc tả và fixture cùng lúc trước khi code; không tự sửa test để che regression.

| Method | Input | Output |
|---|---|---|
| Telex | `tieengs` | tiếng |
| Telex | `tieesng` | tiếng |
| Telex | `vieetj` | việt |
| Telex | `truowngf` | trường |
| Telex | `truwowngf` | trường |
| Telex | `nguyeenx` | nguyễn |
| Telex | `chuyeenr` | chuyển |
| Telex | `nghieeng` | nghiêng |
| Telex | `quas` | quá |
| Telex | `gias` | giá |
| Telex | `gif` | gì |
| Telex | `quys` | quý |
| Telex | `mua s` (space là boundary) | mua s |
| Telex | `muas` | múa |
| Telex | `TIEENGS` | TIẾNG |
| Telex | `DDaaj` | Đậ |
| Telex | `asf` | à |
| Telex | `ass` | as (escape policy) |
| Telex | `aaa` | aa (escape policy) |
| Telex | `asz` | a (remove marks) |
| Telex | `zz` | zz (no valid target) |
| VNI | `tie6ng1` | tiếng |
| VNI | `truong72` | trường (u/o horn cluster) |
| VNI | `d9a8ng5` | đặng |
| VNI | `a11` | a1 (escape policy) |
| VNI | `a10` | a (remove marks) |
| Either / English | `npm install` | npm install |
| Either / English | `https://ponta.dev` | https://ponta.dev |
| Either / English | `user@example.com` | user@example.com |
| Either / English | `127.0.0.1` | 127.0.0.1 |

Thêm fixture `hoaf/hoas/khoer/thuyr` cho cả hai tone policies, mọi thanh × nguyên âm × dấu phụ × case, prefix hợp lệ, strict invalid + restore, mixed-case, emoji/combining chars, non-Latin, key modifiers, blank, CR/LF theo contract adapter. `DDaaj` là ca kiểm thử biến đổi từ phần âm tiết `Đâ` thêm nặng, không phải ví dụ từ vựng; bật free marking cho fixture nếu strict không chấp nhận âm tiết đó. Các fixture tiếng Anh ở bảng được chạy **trong English mode**, không suy ra engine có thể phân loại chính xác tiếng Anh khi đang bật Telex/VNI.

## 6. Runtime và chống mất chữ

### 6.1. Mô hình trạng thái mỗi context

`ContextId` do adapter cung cấp; `FocusEpoch` tăng khi focus/selection/reset thay đổi làm mất ownership; `EventSeq` tăng đơn điệu; `CoreRevision`; snapshot văn bản tin cậy có nguồn, vị trí cursor, anchor, text và mức độ freshness; `owned_span`; trạng thái delivery. Single writer per context; các event queue phải có thứ tự rõ ràng kể cả async callback. Không block toàn desktop/event loop bằng `sleep` trên mỗi phím. Tách queue mô phỏng khỏi transport thật.

```text
Event(ctx, epoch, seq)
  -> validate focus, purpose, capabilities, key origin
  -> core transition (tentative/desired state)
  -> planner(previous trusted state, desired state)
  -> delivery coordinator(ctx, epoch, transaction id)
  -> transport (IBus adapter)
  -> observation if supported
  -> verified / sent-unverified / desynchronized / unsupported
```

Không đồng nhất `desired_state`, `last_sent_state` và `verified_state`. Tín hiệu đã gửi hoặc method reply D-Bus không chứng minh app đã sửa văn bản. Một snapshot matching giúp xác nhận hậu trạng thái trong những điều kiện xác định, không chứng minh quan hệ nhân quả tuyệt đối hoặc freshness nếu protocol không có ID.

### 6.2. Edit planner

- Chỉ lập kế hoạch cho vùng text mà runtime có bằng chứng sở hữu ở sát cursor. So sánh prefix chung theo grapheme/biên Unicode, xóa suffix tối thiểu rồi insert suffix mới. Không xóa byte UTF-8 hoặc cắt combining sequence. Không chạm vùng trước `owned_span`; validate cursor/anchor, selection collapsed, focus epoch và trạng thái snapshot.
- API của từng backend dùng đơn vị khác nhau (IBus `DeleteSurroundingText` là offset/length theo character, không phải byte; xác nhận wire contract [R5][R6]). Planner dùng logical range và adapter chuyển đơn vị có test cho emoji, NFD, ký tự nhiều byte. Không normalize vùng text ứng dụng khi so khớp để tính offset; mapping dựa vào chuỗi gốc.
- `EditPlan` chứa context, epoch, seq, previous/next revision, expected owned suffix, logical delete span, insert text, strategy, operation identity. Không cho adapter tự suy đoán diff từ raw key.
- Không emit lệnh xóa khi snapshot mơ hồ, cursor/selection thay đổi, stale context, thiếu quyền sở hữu hoặc content nhạy cảm. Nếu chỉ chèn ký tự mới cũng phải bảo đảm không trùng transaction đã xử lý.

### 6.3. Delivery strategies

| Strategy | Điều kiện | Quy tắc |
|---|---|---|
| Preedit (mặc định) | Framework hỗ trợ | Update composition, commit khi boundary; không xóa chữ đã commit để sửa dấu. Chế độ không underline bằng thuộc tính preedit nếu client hỗ trợ, không đảm bảo mọi client hiển thị giống nhau. |
| Surrounding text | Profile opt-in, snapshot phù hợp, capability | Chỉ replace owned suffix; theo dõi delete/insert; kiểm tra lại nếu có observation đáng tin; không giả định atomic. |
| Backspace forwarding | Profile riêng, test thực tế | Experimental, chỉ sau M6/M7; rủi ro race; không tự dùng để chữa transaction đang ở trạng thái unknown. |
| Pass-through / English | Unsupported, password, explicit bypass | Không sửa nội dung; trả phím đúng một lần. |

Không dùng clipboard làm delivery, không dùng global keyboard hook, `/dev/input`, root, uinput hoặc compositor injection để khắc phục Wayland. Không tự cài GNOME extension, sửa compositor hoặc thay đổi quyền hệ thống để che lỗi. Nếu sau này nghiên cứu XTest/X11, phải tách adapter opt-in, đánh giá riêng và không dùng trên Wayland.

### 6.4. Transaction state machine

Các state tối thiểu: `Idle`, `Planned`, `Dispatching`, `AwaitingObservation`, `Verified`, `SentUnverified`, `Desynchronized`, `DisabledForContext`. Lưu trạng thái per-context, không retry một thao tác destructive sau khi kết quả chưa rõ.

| Tình huống | Hành vi yêu cầu |
|---|---|
| Focus đổi trước dispatch | Hủy kế hoạch stale; không gửi tới app mới. |
| Focus đổi giữa các bước | Dừng phần chưa gửi; đánh dấu context cũ uncertain; không chuyển insert sang context mới; ghi metadata chẩn đoán, không log chữ. |
| Delete thành công, insert lỗi/không rõ | Không retry mù hoặc xóa thêm. Chỉ recovery khi có snapshot mới đủ điều kiện và policy chứng minh edit an toàn; nếu không, ngừng sửa và báo chế độ degraded. |
| Commit gửi rồi mất ACK/callback | Không gửi lại cùng payload vì có thể nhân đôi; ACK transport không phải app confirmation. |
| Snapshot trễ, cũ, duplicate, reordered | Loại/đánh dấu theo epoch/sequence/freshness nếu có; không coi timestamp đơn thuần là ACK. |
| App không báo surrounding text | Preedit hoặc pass-through; không tiếp tục destructive non-preedit theo giả định. |
| Mất ownership / user click / paste / selection | Invalidate edit scope, không xóa chữ ngoài composition. |
| Queue quá tải | Bounded queue có policy backpressure phù hợp backend, không drop phím đã nhận âm thầm; không pass-through một phím đã consumed/committed. Đánh dấu failure nếu không thể xác định kết quả. |
| Fallback sau lỗi | Chuyển mode tại boundary an toàn; không đưa lại chữ đã commit vào preedit để commit lần hai; giữ phần chưa dispatch nếu xác định được, không tự replay phần uncertain. |

Khi không thể xác định một thao tác đã xảy ra hay chưa, không có cách đảm bảo chính xác tuyệt đối bằng IPC không có transaction/ACK. Thiết kế ưu tiên ngừng destructive edits, expose trạng thái degraded rõ ràng; không tuyên bố đã tự phục hồi nội dung khi chưa kiểm chứng. Không để mất chữ im lặng trở thành hành vi bình thường, nhưng không hứa cứu được mọi chữ nếu upstream đã đánh rơi sự kiện.

### 6.5. Bảo mật và diagnostics

- Password/PIN/sensitive purpose: pass-through, không đọc surrounding text, không giữ composition/history hoặc ghi text; invalidate state khi đổi content type. Không tự thu thập cửa sổ khác hoặc clipboard.
- Log chỉ mode, epoch, seq, revision, operation kind/count, error category, latency bucket, version; không log keyval có thể dựng lại nội dung, raw text, snapshot, committed text hoặc đường dẫn tài liệu. Không hash nội dung gõ để giả lập ẩn danh.
- Replay/fuzz chỉ dùng fixture tổng hợp hoặc test input được maintainer nhập rõ ràng trong test harness; không có tính năng ghi lại keystroke thực tế rồi upload.

## 7. IBus / Linux integration

M6 phải kiểm tra protocol bằng source/header IBus chính thức [R5][R6], không suy đoán D-Bus signatures. Đăng ký component, factory, engine object path/name duy nhất (ví dụ `pontaime`), serialize `IBusText`, properties, preedit attributes và signals đúng kiểu. Kiểm chứng daemon đang dùng bus/address nào; D-Bus session không nhất thiết là IBus transport. Chọn `zbus` nếu proof of concept đủ tin cậy; nếu không, đánh giá binding libibus hoặc FFI giới hạn ở adapter với quyết định được ghi lại. Core không FFI/unsafe. Không tuyên bố toàn hệ thống thuần Rust nếu thực tế phải dùng native libraries.

Cần xử lý `ProcessKeyEvent`, focus in/out/reset, enable/disable, capabilities, content type, cursor/anchor, surrounding text, property activation, pass-through, commit/preedit; optional API khác theo phiên bản. Wire serialization phải có integration test, introspection và mock bus/client. Tạo component XML, executable, icon/license provenance, hướng dẫn user-level/dev install phù hợp distro. Không ghi đè file system của Bamboo/Ngó Sen, không tự đổi bộ gõ mặc định hoặc restart desktop người dùng.

Mặc định PontaIME dùng preedit. Non-preedit theo profile ứng dụng/capability, tắt theo default toàn cục cho tới khi có test thật. Wayland không bảo đảm nhận diện tất cả active application IDs; dùng metadata framework cung cấp, không yêu cầu quyền theo dõi toàn desktop. Nếu không nhận diện được, profile conservative mặc định.

## 8. Chiến lược kiểm thử và release gates

### 8.1. Core

- Unit tests: mọi vowel/diacritic/tone/case hợp lệ; transformation target; tone placement; prefix validation; case, restore, undo và backspace; malformed/unsupported Unicode; mode switch.
- Golden fixture runner: kiểm tra intermediate state, final/commit, decision, revision, không rơi ký tự ranh giới. Fixtures deterministic, hand-reviewed.
- Property tests: cùng input/options → cùng transition; rendered Unicode normalized theo config; tối đa một tone cho âm tiết engine quản lý; không panic; không delete ngoài quyền ownership; replay/snapshot tương đương; no-op invalid không silently drop text; byte/grapheme mapping hợp lệ. Ghi seed/repro khi fail.
- Corpus M4: áp dụng [tiêu chí bao phủ theo quy tắc](docs/M4_COVERAGE.md) đã được maintainer phê duyệt. Liệt kê và kiểm chứng tập dạng viết hợp lệ trong phạm vi đặc tả bằng oracle độc lập, đối chiếu với corpus, ghi rõ các trường hợp thiếu hoặc bị loại và kiểm thử cả hợp lệ, không hợp lệ, ranh giới. Ma trận Telex/VNI phải dẫn tới các ca chạy thật cho mọi nhóm bắt buộc. Số dạng NFC và chuỗi gõ phân biệt chỉ dùng để theo dõi, không phải ngưỡng nghiệm thu. Không lấy production engine hoặc bộ gõ khác làm oracle.
- Fuzz: Unicode/random event stream, 1.000.000+ inputs là mục tiêu campaign dài, tách smoke CI; ghi command, duration, corpus/seed, số lần thực chạy. `cargo-fuzz` có thể cần nightly riêng; core và CI chính stable.

### 8.2. Runtime / mock transport

Fake client có document buffer, cursor, anchor, focus epoch, capability, event scheduler deterministic; mô hình delay/drop/duplicate/reorder từng bước, snapshot stale, cursor move, app external edit, focus switch, reset, password, queue pressure. Dùng fake clock/event scheduler thay vì sleep nondeterministic. Kiểm tra các invariant: không ghi sang context khác, không xóa ngoài owned span, không duplicate dispatch do retry, no silent drop trong flow đã xác nhận, stale snapshot không authorise edit. Với fault mà không thể khôi phục, test đúng kết quả degraded thay vì kỳ vọng text luôn đúng bất chấp upstream drop.

Regression bắt buộc: `as` bình thường, commit đến trước delete, delete không thực hiện, một phần delete, callback trễ, phím Backspace trong lúc pending, key repeat, `tieengs` ở tốc độ cao, `cuxng`/`cuxg` (tùy spec) không bỏ âm cuối do runtime, context A→B giữa delete/insert, input có emoji/NFD trước composition, key shortcut/selection, Enter/Space chỉ một lần. Những nhóm này tham chiếu hiện tượng đã được ghi nhận ở Ngó Sen [R1] nhưng fixture là triển khai độc lập.

Stress deterministic 100.000+ sự kiện (ít nhất một job riêng), gồm nhiều context, nhiều boundary, random fault schedules với seed. Không dùng việc chạy 100k ký tự ASCII đơn giản để thay thế stress lỗi transport.

### 8.3. Desktop compatibility matrix (M7, cần chạy thật)

| Môi trường | App đại diện | Ca thử |
|---|---|---|
| GNOME Wayland | GTK text editor, Firefox, Chromium | Preedit, surrounding, focus, gõ nhanh, CPU bận |
| GNOME X11 (nếu có) | GTK, browser, terminal | focus/context, key ordering |
| KDE Plasma Wayland/X11 | Qt editor, browser | IBus input method availability, preedit/commit |
| Electron | VS Code editor, integrated terminal, app chat | editor vs xterm.js, shortcut, selection |
| Terminal | GNOME Terminal, Konsole | preedit support, command passthrough, raw restore |
| Browser | textarea, contenteditable, input, password | Unicode, selection, composition, sensitive purpose |

Ghi OS/distro, desktop/compositor, framework version, app/version, method, delivery strategy, bước tái hiện, expected/actual, PASS/FAIL/NOT TESTED, ngày test. Dùng test input tổng hợp; test tốc độ 5/10/20/40 event/s, burst/CPU load có kiểm soát và chuyển focus. Không dùng script keyboard injection có quyền toàn máy cho sản phẩm; desktop harness chỉ ở môi trường test có sự đồng ý. Headless mock không thay thế matrix; Claude Code không được đánh dấu desktop PASS khi không có môi trường thật. Phát hành non-preedit chỉ ở profiles có kết quả tốt, các profile chưa kiểm chứng mặc định preedit.

### 8.4. Performance budgets (mục tiêu, không phải kết quả)

| Chỉ số | Mục tiêu ban đầu | Điều kiện đo |
|---|---|---|
| Core hot path P99 | ≤ 10 µs | Release build, input corpus đại diện, ghi CPU/toolchain, không IPC; đo percentile thực, không dùng mean thay P99. |
| Daemon idle RSS | ≤ 10 MiB | Linux thực, không tính daemon IBus/compositor/UI, ghi cách đo; có thể điều chỉnh sau prototype. |
| Event queue | Bounded | Báo peak depth, wait time, memory under burst; không silently drop. |
| Core unsafe | 0 | `#![forbid(unsafe_code)]` và review dependencies riêng. |
| Mạng runtime / AI | 0 | Review dependencies, không telemetry, thử offline. |

Không hy sinh correctness để đạt budget. CI shared runner không làm hard gate latency tuyệt đối nếu chưa có máy benchmark ổn định. Benchmark riêng core, planner, IPC/desktop; ghi sample size và môi trường. Không công bố số khi chưa chạy.

### 8.5. Lệnh quality gates

Sau M0, pin toolchain đã xác minh (stable), lưu command chuẩn trong README/AGENTS. Ví dụ cho workspace hiện hữu:

```sh
rustc --version
cargo --version
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --workspace --release --locked
```

GTK optional/native adapter tách job có dependency phù hợp; không bắt core test cần GTK hoặc display. M0 tạo Cargo.lock trước dùng `--locked`; khi thêm feature, chạy ma trận feature được hỗ trợ thay vì mặc định `--all-features` nếu có tổ hợp loại trừ nhau. Nếu không có toolchain/dependencies/network, ghi command đã chạy + lỗi cụ thể, không bỏ gate hoặc giả PASS. Có thể prefetch bằng `cargo fetch --locked` trong setup phase rồi chạy `--offline` nếu cache đủ. Không cần network lúc bộ gõ chạy. Audit license/dependency với tool phù hợp khi có dữ liệu; offline advisory DB cũ cần ghi hạn chế.

## 9. Milestones và phân công agent

Mỗi milestone là một PR/commit series nhỏ, có mô tả thay đổi, test results, docs update, regression và rollback rõ ràng. Không chạy nhiều agent cùng sửa một file contract, Cargo.lock hoặc workspace root song song; owner integration cập nhật workspace và lockfile. Sau M1 có thể phân song song task độc lập, merge theo dependency.

| M | Deliverables | Acceptance gate |
|---|---|---|
| M0 — Foundation & spec | Kiểm kê repo, pin stable/MSRV, Cargo workspace tối thiểu, `docs/ENGINE_SPEC.md`, `ORTHOGRAPHY.md`, `INPUT_METHODS.md`, decisions, test fixture schema, CI, STATUS | Workspace build/test/fmt/clippy (nếu toolchain có); spec chốt semantics, các lựa chọn chưa chốt có blocker; fixture runner chạy thật. |
| M1 — Unicode | `ponta-core` vowel/diacritic/tone/case, renderer, normalization, round-trip, CLI skeleton | Toàn bộ tổ hợp Unicode hợp lệ round-trip, không unsafe, unsupported text bảo toàn, unit/property tests. Chưa tự nhận Telex hoàn chỉnh. |
| M2 — Orthography | Syllable parser, prefix vs complete validation, tone rules A/B, `gi/qu`, coda | Bảng quy tắc có nguồn/provenance, golden cho cấu trúc và tone, không suy đoán từ. |
| M3 — Input methods | Telex/VNI, transformation, history, commit/boundaries, restore/undo/backspace, CLI đầy đủ | Toàn bộ golden P0 pass, English passthrough và stress buffer overflow. |
| M4 — Core stabilization | Corpus, regression, property/fuzz, benchmark, docs | [Ma trận bao phủ theo quy tắc](docs/M4_COVERAGE.md) đạt; 1.000.000 fuzz executions, 100.000 sự kiện stress, P99 core ≤ 10 µs; không phát hiện mất/nhân đôi input trong phạm vi đã thử hoặc regression; quality gates, RustSec và rà soát độc lập đạt. |
| M5 — Reliable runtime | Context isolation, edit planner, coordinator, fake client, fault tests | Invariant tests và 100k stress campaign; fault → degraded đúng contract, no unsafe cross-context edit. |
| M6 — IBus | D-Bus integration, factory, preedit mặc định, component XML, mock bus, optional non-preedit | Build/integration test, dev install instructions, wire types verified; non-preedit off mặc định. Desktop vẫn NOT TESTED nếu headless. |
| M7 — Compatibility | Desktop matrix, profile opt-in, non-preedit safeguards, fix regression | Người dùng/maintainer chạy thực tế, không critical loss trong các ca đã test; unsupported profiles fallback an toàn. |
| M8 — Settings & packaging | Config/migrations, macro, VIQR/custom nếu đủ gate, GTK4 UI độc lập, packages, diagnostics | Config atomic save/reload, UI không cản daemon, cài/nâng cấp/gỡ không phá IME khác; docs release. |
| M9 — Expansion | Fcitx5/Windows/macOS/WASM/FFI nếu cần | Từng adapter có gate độc lập; core không bị kéo dependency OS. |

Dependency: M0 → M1 → M2 → M3 → M4 → M5 → M6 → M7 → M8; M9 sau release ổn định. Sau khi API/contract M1–M3 ổn định, có thể cho agent viết test corpus, fake transport hoặc config song song, nhưng runtime phải qua M5 trước merge IBus production. UI có thể mock trước nhưng không phải ưu tiên release. M8 có thể chia UI/config/packaging thành PR nhỏ.

## 10. CLI và cấu hình

CLI đề xuất, chuẩn hóa trong M0/M3:

```sh
# Sau khi M3 hoàn thành:
cargo run -p ponta-cli -- convert --method telex 'tieengs Vieetj'
cargo run -p ponta-cli -- convert --method vni 'tie6ng1'
cargo run -p ponta-cli -- replay --fixture tests/fixtures/golden/telex.json
```

CLI convert/replay nhận dữ liệu người dùng cung cấp trực tiếp, không bắt phím toàn hệ thống. Nên có exit code khác 0 cho fixture fail, stdout machine-readable tùy chọn, stderr lỗi. Khi nhập từ stdin, không log/ghi lại dữ liệu. Hướng dẫn CLI ở M1 chỉ dùng API thực sự đã implement, không ghi command chưa tồn tại thành command đã chạy.

Config mẫu schema (đề xuất, không coi là implementation sẵn có):

```json
{
  "schema_version": 1,
  "enabled": true,
  "input_method": "telex",
  "tone_policy": "first_on_open_oa_oe_uy",
  "strict_structure": false,
  "free_marking": true,
  "output_normalization": "nfc",
  "delivery_mode": "preedit",
  "non_preedit_opt_in": false,
  "application_profiles": [],
  "macros": []
}
```

M0 giải quyết tương tác `strict_structure` và `free_marking` (ví dụ enum validation policy thay hai boolean mâu thuẫn). Default đề xuất flexible/free marking, cho phép explicit strict; không tự đoán từ/dấu. Config versioned, validate lỗi trước apply, atomic write + permissions phù hợp, không sửa file config Bamboo/Ngó Sen, không chứa lịch sử gõ. Live reload chỉ tại boundary an toàn; options snapshot nhất quán trong composition. Macro là expansion từ khóa chính xác do user thiết lập, không có prediction. App profile chỉ dùng ID metadata framework cho phép.

## 11. Claude Code setup and execution

1. Extract the handoff into the root of a new `ponta-ime` repository. If the repository already exists, review and merge these instruction files without overwriting existing work. Keep the `.claude/` directory intact.
2. Run `claude` from the repository root using normal permission prompts. Check `CLAUDE.md`, `AGENTS.md`, and the project subagents via `/agents`. If custom agents are unavailable, the main session can perform their assigned work sequentially. See [R7].
3. Use Task 01 (M0 + M1) in `CLAUDE_TASKS.md` or paste `START_PROMPT.txt`. Inspect the toolchain (`rustc`, `cargo`, `rustfmt`, `clippy`) before making changes. Do not install OS packages or change input-method settings without explicit user approval. M0-M4 must not require a graphical desktop.
4. The lead session coordinates specialist subagents, owns shared contracts, root manifests and Cargo.lock, integrates changes, runs quality gates and updates `docs/STATUS.md`. One milestone at a time; delegate independent work only after contracts and file ownership are agreed. See `CLAUDE.md` for detailed rules.
5. During development Cargo may fetch approved dependencies. The shipped input method must work offline. Keep all real typed content, credentials, and system secrets outside logs, agent prompts and fixtures. Use only synthetic input during tests.
6. Perform a separate reviewer pass after implementation. Review the diff, actual test counts and exit statuses before proceeding. Do not commit or push without user approval. Desktop checks on a headless container remain NOT TESTED; a local graphical session must be verified explicitly with a manual test plan. Never install or activate an unfinished IME automatically.

## 12. Definition of Done cho 1.0

- [ ] Core Rust độc lập, Telex/VNI và P0 golden/corpus/property tests đạt, license/provenance rõ.
- [ ] English mode/shortcut, Unicode, history, overflow, boundaries đúng hợp đồng; không có AI, prediction, telemetry.
- [ ] Runtime kiểm thử fault injection, context isolation, owned span và recovery/degraded policy.
- [ ] Linux IBus đăng ký, nhập liệu, focus, reset, sensitive input, preedit ổn định; không phá bộ gõ khác.
- [ ] Non-preedit có profiles kiểm chứng thực tế và giới hạn được mô tả; default an toàn, không destructive fallback mù.
- [ ] Desktop matrix có evidence thực tế cho platform được tuyên bố hỗ trợ; các ca chưa chạy ghi NOT TESTED.
- [ ] CLI, tài liệu user/dev, config, package tối thiểu, cài/nâng cấp/gỡ có test; không root runtime.
- [ ] CI xanh, build reproducible ở mức toolchain/dependency lock, kết quả benchmark có số liệu thật hoặc ghi chưa đạt/đo.
- [ ] Không còn known P0/P1 blocker về mất chữ trên phạm vi hỗ trợ công bố; có quy trình báo bug bằng fixture tổng hợp không thu thập nội dung người dùng.

## 13. Các quyết định cần xác nhận và giới hạn

- Tên PontaIME, tên crate, MIT cho repo mới, default tone policy A, default free marking, escape semantics và giới hạn buffer là đề xuất thiết kế; Claude Code ghi rõ vào DECISIONS và không âm thầm đổi. Giấy phép cần maintainer duyệt trước release. Nếu spec gặp trường hợp mâu thuẫn, ưu tiên bảo toàn input và viết decision record.
- Distro/version/IME đang dùng trên máy người dùng và ứng dụng hay mất chữ chưa được cung cấp; chưa xác định nguyên nhân cụ thể. Không mô tả Ngó Sen như nguồn lỗi duy nhất.
- Chưa xác minh repo nguồn đã tồn tại hay trống, chưa build prototype, chưa benchmark, chưa chạy desktop. Tài liệu này là handoff để Claude Code thực hiện chứ không phải release report.
- Non-preedit và pure Rust ở biên IBus cần POC. Nếu transport không thể đảm bảo sửa chữ an toàn, giới hạn profile hoặc giữ preedit; không workaround bằng quyền xâm lấn hệ thống.
- Không triển khai Fcitx5, Windows, macOS, UI hoặc prediction sớm. Không có AI ở bất kỳ milestone nào.

## 14. Nguồn kỹ thuật tham khảo

Các nguồn chỉ dùng tham khảo giao thức, Unicode, quy ước và nhóm lỗi; không sao chép implementation hoặc corpus không rõ license.

- [R1] Ngó Sen changelog — https://github.com/ngosen/ngosen/blob/main/CHANGELOG.md ; issues — https://github.com/ngosen/ngosen/issues
- [R2] Unicode UAX #15, Normalization Forms — https://www.unicode.org/reports/tr15/
- [R3] Unicode UAX #29, Text Segmentation — https://www.unicode.org/reports/tr29/
- [R4] Quy tắc đặt dấu thanh trong tiếng Việt (VOER) — https://www.voer.edu.vn/m/quy-tac-dat-dau-thanh-trong-tieng-viet/3ea5fb8e ; dùng để đối chiếu, bổ sung nguồn ngôn ngữ học/đặc tả riêng khi M0 xây bảng quy tắc.
- [R5] IBus Engine source/introspection — https://github.com/ibus/ibus/blob/main/src/ibusengine.c
- [R6] IBus InputContext source, offset/commit/preedit — https://github.com/ibus/ibus/blob/main/src/ibusinputcontext.c
- [R7] Claude Code project instructions, subagents and permissions: https://code.claude.com/docs/en/memory ; https://code.claude.com/docs/en/sub-agents ; https://code.claude.com/docs/en/permissions
- Bamboo upstream (baseline hành vi, không copy source) — https://github.com/bambooengine/ibus-bamboo
- Rust Cargo book — https://doc.rust-lang.org/cargo/

**Kết luận:** xây engine tiếng Việt deterministic, kiểm chứng core độc lập trước, tiếp đến runtime chống mất chữ và cuối cùng adapter IBus. Release theo bằng chứng, không theo số lượng tính năng hay cam kết hiệu năng chưa đo.
