// Mẫu test đo tương phản thanh điều hướng (DESIGN_SYSTEM.md mục 1.1 v5.2.0, XD-0061).
// Chép vào test/ của app Flutter, sửa dòng import + hàm taoTheme() cho đúng app, chạy `flutter test`.
// Đo ở CẢ Sáng và Tối: biểu tượng đang chọn trên viên chỉ báo (>= 3:1), biểu tượng chưa chọn trên nền thanh (>= 3:1),
// nhãn tab đang chọn trên nền thanh (>= 4.5:1). Màu có độ trong suốt được trộn lên nền phía sau trước khi đo.
// Mẫu đo NavigationBar; app có NavigationRail/TabBar thêm test cùng cách (selectedIconTheme/indicatorColor, labelColor/indicator).
import 'dart:math' as math;

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

// SỬA: import theme của app, vd. import 'package:tsuscan/ui/theme.dart';
ThemeData taoTheme(Brightness b) => throw UnimplementedError('SỬA: trả ThemeData thật của app cho chế độ $b');

double _kenh(double c) => c <= 0.04045 ? c / 12.92 : math.pow((c + 0.055) / 1.055, 2.4).toDouble();
double _doSang(Color c) => 0.2126 * _kenh(c.r) + 0.7152 * _kenh(c.g) + 0.0722 * _kenh(c.b);
double tuongPhan(Color a, Color b) {
  final x = _doSang(a), y = _doSang(b);
  return (math.max(x, y) + 0.05) / (math.min(x, y) + 0.05);
}

Color _tron(Color tren, Color duoi) => Color.alphaBlend(tren, duoi);

void main() {
  for (final b in [Brightness.light, Brightness.dark]) {
    final ten = b == Brightness.light ? 'Sáng' : 'Tối';
    test('Thanh điều hướng - $ten: biểu tượng tương phản với nền thật', () {
      final t = taoTheme(b);
      final nb = t.navigationBarTheme;
      final cs = t.colorScheme;
      expect(nb.iconTheme, isNotNull, reason: 'NavigationBarThemeData MUST đặt iconTheme (DESIGN_SYSTEM 1.1)');
      final nen = nb.backgroundColor ?? cs.surfaceContainer;
      final vien = _tron(nb.indicatorColor ?? cs.secondaryContainer, nen);
      const chon = {WidgetState.selected};
      final iconChon = nb.iconTheme!.resolve(chon)?.color;
      final iconThuong = nb.iconTheme!.resolve(const <WidgetState>{})?.color;
      expect(iconChon, isNotNull, reason: 'iconTheme MUST có màu cho trạng thái đang chọn');
      expect(iconThuong, isNotNull, reason: 'iconTheme MUST có màu cho trạng thái thường');
      expect(tuongPhan(_tron(iconChon!, vien), vien), greaterThanOrEqualTo(3.0), reason: 'biểu tượng đang chọn / viên chỉ báo');
      expect(tuongPhan(_tron(iconThuong!, nen), nen), greaterThanOrEqualTo(3.0), reason: 'biểu tượng chưa chọn / nền thanh');
      final chu = nb.labelTextStyle?.resolve(chon)?.color;
      if (chu != null) {
        expect(tuongPhan(_tron(chu, nen), nen), greaterThanOrEqualTo(4.5), reason: 'nhãn tab đang chọn / nền thanh');
      }
    });
  }
}
