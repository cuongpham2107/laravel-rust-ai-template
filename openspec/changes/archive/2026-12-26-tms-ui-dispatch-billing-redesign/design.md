# Design

## Context

Xem `proposal.md`. Hai trang custom React `DispatchBoard.tsx` và `TripStatistics.tsx` đã có đầy đủ backend handler cho mọi thao tác điều phối và chốt cước; đợt này tập trung bổ sung phân trang server-side cho `TripStatistics` và thiết kế lại trải nghiệm hiển thị sát `tms-asgt` (`5` tab kiểm soát xe + `3` tab thống kê chuyến & 2 tầng header 4 mốc A/B/C/D).

## Goals / Non-Goals

**Goals:**
- Phân trang server-side thực sự tại `TripStatisticsReport` (trả về tối đa `per_page` dòng + metadata `pagination`), giữ nguyên mọi nút thao tác sửa cước, chốt bảng kê, gắn hóa đơn, hủy chốt, xuất Excel, import cân kiện & import chuyến hoàn thành.
- Tái cấu trúc `VehicleDispatchBoard` thành 5 tab đúng nghiệp vụ điều phối (`control`, `rented`, `shifts`, `plan`, `maintenance`), nhóm theo ga/địa điểm và tô màu trạng thái dễ quét nhanh.

**Non-Goals:**
- Không đổi endpoint handler POST hay quy tắc tính cước / chốt cước đã nghiệm thu.

## Rust interface

```rust
// Metadata phân trang trả về cho TripStatistics.tsx.
#[derive(Serialize)]
pub struct TripStatisticsPagination {
    pub current_page: usize,
    pub per_page: usize,
    pub total: usize,
    pub last_page: usize,
    pub from: usize,
    pub to: usize,
}
```

## Risks / Trade-offs

- [Tương thích ngược với bộ test cũ của `trip_statistics_parity` và `dispatch_board_parity`] → Giữ nguyên các field prop hiện có (chỉ bổ sung field mới `pagination`, `tab_counts`, `area_counts`, `checkpoint_times`, `station_groups`, `shift_summary`) và mặc định `per_page = 50` nên các test cũ có ít hơn 50 chuyến vẫn thấy đủ tất cả bản ghi trên trang 1.
