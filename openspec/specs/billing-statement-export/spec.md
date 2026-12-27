# billing-statement-export Specification

## Purpose

Quy định cách đọc số tiền VND bằng chữ tiếng Việt và xuất file Excel bảng kê cước theo mẫu từng khách hàng hoàn toàn từ dữ liệu đã chốt để luôn bất biến khi tải lại.

## Requirements

### Requirement: Đọc số tiền VND bằng chữ tiếng Việt
Hệ thống SHALL chuyển số tiền VND thành chữ tiếng Việt chuẩn: viết hoa chữ cái đầu, thêm "đồng chẵn" (riêng `0` trả về `"Không đồng"`), dùng đúng `"không trăm"`, `"linh"`, `"mười"`, `"mốt"` (khi hàng chục >= 2 và đơn vị = 1), `"lăm"` (khi hàng chục >= 1 và đơn vị = 5), và dấu phẩy ngăn cách các nhóm nghìn/triệu/tỷ.

#### Scenario: Đọc các mốc số tiền điển hình
- **WHEN** chuyển các số `0`, `105`, `1.005.021`, `1.613.520`, `25.000.000`
- **THEN** kết quả lần lượt là `"Không đồng"`, `"Một trăm linh năm đồng chẵn"`, `"Một triệu, không trăm linh năm nghìn, không trăm hai mươi mốt đồng chẵn"`, `"Một triệu, sáu trăm mười ba nghìn, năm trăm hai mươi đồng chẵn"`, `"Hai mươi lăm triệu đồng chẵn"`

### Requirement: Xuất file Excel bảng kê cước theo mẫu từng khách từ bản chốt
Hệ thống SHALL xuất file `.xlsx` theo mã mẫu khách (`ADVANT`, `ALSB`, `ASGL`, `ASGL_HANG_LE`, …) với tiêu đề 2 tầng, cột phí riêng theo mã `fee_types`, cột `fee_rest` gom các phí còn lại, dòng tổng cộng và dòng số tiền bằng chữ. Dữ liệu xuất MUST đọc từ `trip_settlements` và `trip_settlement_items` đã chốt, không đọc lại tên khách hay đơn giá hiện tại. Chuyến chưa có bản chốt MUST bị từ chối khi xuất bảng kê chính thức.

#### Scenario: Tải lại bảng kê sau khi đổi tên khách và đổi bảng giá
- **GIVEN** 2 chuyến của khách "Công ty A" đã được chốt cước với tổng 3.500.000 đ
- **AND** sau khi chốt, tên khách bị đổi thành "Công ty B" và giá cước tăng thêm 200.000 đ
- **WHEN** xuất Excel bảng kê theo 2 bản chốt đó
- **THEN** file `.xlsx` vẫn ghi tên "Công ty A", tổng 3.500.000 đ và dòng chữ `"Ba triệu, năm trăm nghìn đồng chẵn"`

#### Scenario: Xuất bảng kê có phí chưa nằm trong cột riêng của mẫu
- **GIVEN** mẫu bảng kê có cột `fee:dgr_permit` và cột `fee_rest`, chuyến chốt có phí `dgr_permit` 300.000 đ và phí cầu đường 90.000 đ
- **WHEN** xuất Excel bảng kê
- **THEN** cột `Phí VCHNH` ghi 300.000, cột `Phí khác` ghi 90.000 và tổng khớp đúng số tiền bản chốt

#### Scenario: Từ chối xuất bảng kê khi danh sách có chuyến chưa chốt
- **WHEN** yêu cầu xuất bảng kê cho một chuyến chưa có bản chốt hiệu lực
- **THEN** hệ thống từ chối và báo phải chốt cước trước khi xuất

### Requirement: Cột mã đơn hàng, mẫu bảng kê SDS_HCM, bố cục từng điểm giao và sheet đơn hàng ngoài
Dịch vụ xuất bảng kê và xuất chuyến SHALL:
1. Hiển thị cột `Mã đơn hàng` trên mọi mẫu bảng kê hàng ngoài.
2. Cung cấp mẫu bảng kê `SDS_HCM` kèm cột chi phí bốc xếp (`loading_unloading`).
3. Hỗ trợ xuất bố cục theo từng điểm giao (per-drop) cho chuyến đa điểm.
4. Xuất sheet Excel Đơn hàng ngoài với ngày phát sinh lấy theo ngày đóng hàng (`Asia/Ho_Chi_Minh`), bổ sung cột thời gian di chuyển bình quân và thời gian vào kho, đồng thời tính thời gian di chuyển/vào kho vào chi tiết chờ lái xe.

#### Scenario: Xuất bảng kê mẫu SDS_HCM có phí bốc xếp và mã đơn hàng
- **WHEN** kế toán xuất bảng kê khách hàng theo mẫu `SDS_HCM` cho chuyến có mã đơn `HN-1001` và phụ phí `loading_unloading = 300.000` VND
- **THEN** tệp Excel trả về có cột `Mã đơn hàng` chứa `HN-1001` và cột `Chi phí bốc xếp` chứa `300.000`
