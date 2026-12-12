# PontaIME — Task prompts for Claude Code

Place the specification, AGENTS.md, CLAUDE.md and .claude/ in the repository root before starting. Use the main session as lead. Follow the delegation matrix in CLAUDE.md and request approval before commits or pushes. Run one task at a time; review and merge the result before moving to the next dependent task. Prompts are in Vietnamese; code identifiers and technical docs may be English or Vietnamese consistently. The product itself must not include AI.

## Task 01 — M0 + M1 (copy this first)

```text
Bạn là coding agent triển khai PontaIME, một bộ gõ tiếng Việt độc lập bằng Rust.

Đọc kỹ AGENTS.md và PontaIME_IMPLEMENTATION_SPEC.md. Kiểm tra repo hiện tại, git status, license, toolchain và các file có sẵn; giữ nguyên công việc của người dùng.

Thực hiện ngay M0 và M1, tạo mã nguồn thực tế, không chỉ viết kế hoạch:
- Khởi tạo Cargo workspace tối thiểu với ponta-core và ponta-cli nếu chưa có; pin Rust stable/MSRV đã xác minh, Cargo.lock, CI fmt/clippy/test/build.
- Viết docs/ENGINE_SPEC.md, ORTHOGRAPHY.md, INPUT_METHODS.md, DECISIONS.md, TESTING.md, ROADMAP.md, STATUS.md. Chốt semantics API, tone, raw/undo/backspace/restore, validation policy và schema golden fixtures theo đặc tả.
- Xây dựng Unicode core độc lập: vowel, diacritic, tone, case, chữ đ/Đ, renderer NFC/NFD, round-trip và bảo toàn ký tự không được hỗ trợ. Core forbid unsafe_code. Tạo CLI tối thiểu để thử phần thực sự đã implement.
- Tạo fixture runner và unit/property tests cho mọi tổ hợp Unicode hợp lệ, case, NFD, non-Latin/emoji; không tuyên bố Telex/VNI đầy đủ nếu chưa triển khai M2/M3.
- Chạy quality gates thực tế và cập nhật docs/STATUS.md, ghi rõ command, exit status, test count, blocker và các quyết định.

Cấm AI/ML/LLM, đoán dấu/từ, gợi ý từ, telemetry, thu thập nội dung gõ. Không sử dụng core Bamboo/UniKey/Ngó Sen. Không làm IBus, Fcitx5, GTK, Windows/macOS hoặc non-preedit ở lượt này. Không tự thay license hiện có. Nếu headless/thiếu toolchain, ghi NOT RUN/NOT TESTED chính xác, không giả kết quả. Khi xong, trả diff/code và báo cáo hoàn thành M0/M1, đề xuất M2 tiếp theo.
```

## Task 02 — M2: Orthography

```text
Đọc AGENTS.md, đặc tả, docs/STATUS.md và kết quả M0/M1. Xác minh gate trước đã đạt. Triển khai M2: syllable parser, onset/medial/nucleus/coda, trạng thái prefix vs complete vs invalid, tone placement với hai quy ước, gi/qu, cụm nguyên âm và âm cuối. Bảng quy tắc có provenance, không dùng dictionary để đoán và không AI. Tạo golden tests cho từng quy tắc, cả prefix đang gõ và trường hợp bất hợp lệ. Chạy fmt/clippy/test/build, cập nhật decisions/status. Không làm adapter hoặc UI. Báo cáo kết quả và blocker cụ thể.
```

## Task 03 — M3: Telex / VNI

```text
Tiếp tục đúng trạng thái repo, đọc spec và decisions. Triển khai M3: parser Telex/VNI, semantic commands, transformations và tone relocation; raw preservation, escape, remove marks, Undo/Backspace/RestoreRaw, mode/boundary/commit, Unicode/case, overflow policy. Hoàn thiện ponta-cli convert/replay. Tạo golden fixtures intermediate + final + commit/pass-through, gồm ca gõ nhanh logic deterministic, dấu trước/sau coda, English mode. Mọi khác biệt với spec phải ghi decision; không chỉnh expected để che bug. Chạy full quality gates, cập nhật STATUS. Không thêm AI, prediction, engine dependency, IBus/UI.
```

## Task 04 — M4: Core stabilization

```text
Đánh giá M0–M3 theo acceptance gates. Triển khai M4: corpus có provenance, oracle độc lập kiểm chứng tập dạng viết trong phạm vi đặc tả và đối chiếu corpus, ma trận Telex/VNI kiểm thử toàn bộ nhóm quy tắc bắt buộc (docs/M4_COVERAGE.md), property/regression, 1.000.000 fuzz executions, 100.000 stress events, P99 core ≤ 10 µs. Số dạng viết và chuỗi raw phân biệt chỉ để theo dõi. Chạy quality gates, RustSec và rà soát độc lập; ghi actual, seed, duration, test count và benchmark method. Không đóng gate khi thiếu bao phủ bắt buộc, còn advisory chưa xử lý hoặc có regression/mất/nhân đôi input trong phạm vi đã thử. Không đổi semantics tùy tiện; không suy diễn kết quả UI/desktop từ headless.
```

## Task 05 — M5: Reliable runtime

```text
Triển khai ponta-runtime theo DELIVERY_SPEC và mục 6 của báo cáo. Single writer per context, focus epoch/seq/revision, tách desired/sent/verified, owned span edit planner, Unicode offsets, deterministic scheduler và delivery coordinator. Mock transport mô phỏng delay/drop/reorder/duplicate, partial deletion, stale snapshot, focus switch, key repeat, queue pressure và sensitive fields. Không retry destructive khi unknown; degraded state rõ ràng. Test invariants và stress 100k sự kiện với fault schedule. Chạy quality gates, ghi số liệu thực, docs/STATUS. Không làm IBus/UI/AI trong task này.
```

## Task 06 — M6: IBus adapter

```text
Chỉ bắt đầu khi M5 gate đạt. Xác minh IBus wire protocol từ upstream; POC kết nối bus/factory/engine, serialize IBusText, focus, reset, capabilities, content type, ProcessKeyEvent, commit/preedit và component XML. Chọn zbus nếu POC phù hợp; ghi decision nếu cần adapter FFI giới hạn. Preedit mặc định, non-preedit opt-in/experimental, không gửi thao tác destructive khi thiếu ownership. Mock bus/integration tests và dev install instructions không phá IME khác. Không root runtime, không global hook/clipboard. Headless không được đánh dấu desktop PASS. Chạy checks và cập nhật status.
```

## Task 07 — M7: Desktop compatibility

```text
Đọc docs/STATUS, DELIVERY_SPEC và COMPATIBILITY. Chuẩn bị test harness/hướng dẫn test thật theo matrix GNOME Wayland/X11, GTK/Qt, Chromium/Firefox, Electron/terminal. Chạy những gì môi trường thực sự hỗ trợ; ghi rõ NOT TESTED cho desktop không có. Thêm profile opt-in non-preedit và fix regression có fixture tái hiện; không tự bật rộng khi chưa test. Không dựa vào sleep cố định hoặc retry mù. Dùng synthetic input, không thu log nội dung người dùng. Ghi evidence và blocker release, cập nhật status.
```

## Task 08 — M8: Settings, features and packaging

```text
Khi M7 đủ evidence cho phạm vi hỗ trợ, hoàn thiện M8: config schema/migration/atomic reload, macro explicit, profiles, shortcut, VIQR/custom nếu đủ test, settings GTK4 tách daemon, packages theo distro mục tiêu, user/developer docs và diagnostics metadata-only. Không AI, không prediction, không telemetry. Cài/nâng cấp/gỡ không thay đổi IME khác, không root runtime. Chạy quality gates và package tests thực, đánh giá DoD 1.0; ghi từng mục PASS/FAIL/NOT TESTED. Không tự tuyên bố release hoặc mở rộng platform khi còn blocker.
```

## Task 09 (optional) - M9: Platform expansion

```text
Only begin after the Linux release gate has passed and the maintainer explicitly chooses a target platform. Read the specification and STATUS. Have ponta-architect define the platform contract and acceptance gate; ponta-linux-integration can investigate Fcitx5 if that is the chosen target. Implement one adapter at a time. Preserve the pure Rust core and the no-AI/offline/privacy rules. Verify real platform integration, packaging, focus and sensitive-input behavior. Record unsupported or untested behavior. Do not expand to other platforms automatically.
```

## Optional — Independent review task (after any milestone)

```text
Review PR hiện tại độc lập theo AGENTS.md và PontaIME_IMPLEMENTATION_SPEC.md. Tìm lỗi mất dữ liệu, Unicode offsets, raw history, race/retry/focus, privacy, dependency/license và test giả hoặc thiếu coverage. Ưu tiên lỗi P0/P1, dẫn file/line và fixture tái hiện. Chạy checks thực tế nếu có thể; không thay đổi scope, không tự sửa hàng loạt. Phân biệt known issue, giả thuyết và NOT TESTED. Đưa verdict merge/block kèm lý do và đề xuất sửa tối thiểu.
```
