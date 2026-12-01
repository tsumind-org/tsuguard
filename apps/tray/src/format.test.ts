import { formatDate, formatDateTime, severityOf } from "./format";

describe("định dạng", () => {
  it("ngày DD/MM/YYYY và giờ HH:mm DD/MM/YYYY theo giờ máy", () => {
    const seconds = new Date(2027, 1, 1, 9, 5).getTime() / 1000;
    expect(formatDate(seconds)).toBe("01/02/2027");
    expect(formatDateTime(seconds)).toBe("09:05 01/02/2027");
  });

  it("mức nghiêm trọng cả nhãn Việt (S4) lẫn mã Anh (S8)", () => {
    expect(severityOf("nghiêm trọng")).toEqual({ label: "Nghiêm trọng", tone: "danger" });
    expect(severityOf("high").label).toBe("Cao");
    expect(severityOf("trung bình").tone).toBe("warning");
    expect(severityOf("lạ").label).toBe("lạ");
  });
});
