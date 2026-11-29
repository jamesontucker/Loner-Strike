// Draws the slot-5 healing items' HUD icons as raw 256x256 gray sheets (see build.py)
import CoreGraphics
import CoreText
import Foundation

let W = 256, H = 256
func makeCtx() -> CGContext {
    let c = CGContext(data: nil, width: W, height: H, bitsPerComponent: 8, bytesPerRow: W,
                      space: CGColorSpaceCreateDeviceGray(), bitmapInfo: CGImageAlphaInfo.none.rawValue)!
    c.setFillColor(gray: 0, alpha: 1); c.fill(CGRect(x: 0, y: 0, width: W, height: H))
    // top-left origin like the sprite
    c.translateBy(x: 0, y: CGFloat(H)); c.scaleBy(x: 1, y: -1)
    return c
}
func g(_ v: Int) -> CGFloat { CGFloat(v) / 255.0 }

func label(_ c: CGContext, _ s: String, x: CGFloat, y: CGFloat, v: Int) {
    let font = CTFontCreateWithName("Arial-BoldItalicMT" as CFString, 9.5, nil)
    let attrs: [NSAttributedString.Key: Any] = [NSAttributedString.Key(kCTFontAttributeName as String): font, NSAttributedString.Key(kCTForegroundColorAttributeName as String): CGColor(gray: g(v), alpha: 1), NSAttributedString.Key(kCTKernAttributeName as String): 0.6]
    let line = CTLineCreateWithAttributedString(NSAttributedString(string: s, attributes: attrs))
    c.saveGState()
    c.translateBy(x: x, y: y); c.scaleBy(x: 1, y: -1)
    c.textPosition = .zero
    CTLineDraw(line, c)
    c.restoreGState()
}

func shaded(_ c: CGContext, _ p: CGPath, top: Int, bottom: Int, edge: Int, lw: CGFloat = 1.5) {
    c.saveGState(); c.addPath(p); c.clip()
    let grad = CGGradient(colorsSpace: CGColorSpaceCreateDeviceGray(), colors: [CGColor(gray: g(top), alpha: 1), CGColor(gray: g(bottom), alpha: 1)] as CFArray, locations: [0, 1])!
    let bb = p.boundingBox
    c.drawLinearGradient(grad, start: CGPoint(x: bb.midX, y: bb.minY), end: CGPoint(x: bb.midX, y: bb.maxY), options: [])
    c.restoreGState()
    c.addPath(p); c.setStrokeColor(gray: g(edge), alpha: 1); c.setLineWidth(lw); c.strokePath()
}

// one 170x45 cell at (ox, oy); k: 0 bandage, 1 medkit, 2 drink; sel: the selected (brighter) look
func cell(_ c: CGContext, ox: CGFloat, oy: CGFloat, k: Int, sel: Bool) {
    // CS's scanline backdrop
    for y in 0..<45 {
        c.setFillColor(gray: g(y % 2 == 0 ? 29 : 21), alpha: 1)
        c.fill(CGRect(x: ox, y: oy + CGFloat(y), width: 170, height: 1))
    }
    let b = sel ? 1.0 : 0.82
    func v(_ x: Int) -> Int { min(255, Int(Double(x) * b)) }
    c.saveGState(); c.translateBy(x: ox, y: oy)
    if sel { c.setShadow(offset: .zero, blur: 3, color: CGColor(gray: g(150), alpha: 1)) }
    switch k {
    case 0: // a bandage roll with its end unrolled to the left
        let strip = CGMutablePath()
        strip.move(to: CGPoint(x: 112, y: 30))
        strip.addCurve(to: CGPoint(x: 74, y: 30), control1: CGPoint(x: 99, y: 36), control2: CGPoint(x: 86, y: 22))
        strip.addLine(to: CGPoint(x: 72, y: 38))
        strip.addCurve(to: CGPoint(x: 112, y: 38), control1: CGPoint(x: 86, y: 30), control2: CGPoint(x: 95, y: 44))
        strip.closeSubpath()
        shaded(c, strip, top: v(200), bottom: v(120), edge: v(225), lw: 1.2)
        // the strip's weave
        c.setStrokeColor(gray: g(v(90)), alpha: 1); c.setLineWidth(0.8)
        for i in stride(from: 80, to: 110, by: 6) { c.move(to: CGPoint(x: CGFloat(i), y: 29)); c.addLine(to: CGPoint(x: CGFloat(i) + 1, y: 39)); }
        c.strokePath()
        // the roll: a short cylinder seen from the side, its face round on the right
        let body = CGPath(roundedRect: CGRect(x: 104, y: 7, width: 36, height: 32), cornerWidth: 4, cornerHeight: 4, transform: nil)
        shaded(c, body, top: v(215), bottom: v(110), edge: v(235))
        let face = CGPath(ellipseIn: CGRect(x: 128, y: 7, width: 24, height: 32), transform: nil)
        shaded(c, face, top: v(235), bottom: v(150), edge: v(250))
        // the spiral on its face
        c.setStrokeColor(gray: g(v(95)), alpha: 1); c.setLineWidth(1.1)
        for r in [CGFloat(8.5), 6, 3.5] { c.addEllipse(in: CGRect(x: 140 - r * 0.75, y: 23 - r, width: r * 1.5, height: r * 2)) }
        c.strokePath()
        c.setFillColor(gray: g(v(60)), alpha: 1); c.fillEllipse(in: CGRect(x: 138.5, y: 21, width: 3, height: 4))
        label(c, "BANDAGE", x: 7, y: 42, v: v(205))
    case 1: // a medkit case: handle, body, a cross
        let handle = CGMutablePath()
        handle.addRoundedRect(in: CGRect(x: 92, y: 3, width: 30, height: 10), cornerWidth: 4, cornerHeight: 4)
        handle.addRoundedRect(in: CGRect(x: 97, y: 7, width: 20, height: 6), cornerWidth: 2, cornerHeight: 2)
        c.saveGState(); c.addPath(handle); c.setFillColor(gray: g(v(170)), alpha: 1); c.fillPath(using: .evenOdd); c.restoreGState()
        let box = CGPath(roundedRect: CGRect(x: 70, y: 11, width: 74, height: 30), cornerWidth: 5, cornerHeight: 5, transform: nil)
        shaded(c, box, top: v(220), bottom: v(105), edge: v(240))
        // the lid's seam and the latches
        c.setStrokeColor(gray: g(v(85)), alpha: 1); c.setLineWidth(1)
        c.move(to: CGPoint(x: 71, y: 17)); c.addLine(to: CGPoint(x: 143, y: 17)); c.strokePath()
        c.setFillColor(gray: g(v(240)), alpha: 1)
        c.fill(CGRect(x: 76, y: 15, width: 6, height: 5)); c.fill(CGRect(x: 132, y: 15, width: 6, height: 5))
        // the cross, cut in dark with a bright rim
        let cross = CGMutablePath()
        cross.addRect(CGRect(x: 102, y: 20, width: 10, height: 19))
        cross.addRect(CGRect(x: 97.5, y: 24.5, width: 19, height: 10))
        c.saveGState(); c.setShadow(offset: .zero, blur: 0, color: nil)
        c.addPath(cross); c.setFillColor(gray: g(v(40)), alpha: 1); c.fillPath()
        c.setStrokeColor(gray: g(v(250)), alpha: 1); c.setLineWidth(1.2)
        let rim = CGMutablePath()
        rim.move(to: CGPoint(x: 102, y: 20)); rim.addLine(to: CGPoint(x: 112, y: 20)); rim.addLine(to: CGPoint(x: 112, y: 24.5)); rim.addLine(to: CGPoint(x: 116.5, y: 24.5))
        rim.addLine(to: CGPoint(x: 116.5, y: 34.5)); rim.addLine(to: CGPoint(x: 112, y: 34.5)); rim.addLine(to: CGPoint(x: 112, y: 39)); rim.addLine(to: CGPoint(x: 102, y: 39))
        rim.addLine(to: CGPoint(x: 102, y: 34.5)); rim.addLine(to: CGPoint(x: 97.5, y: 34.5)); rim.addLine(to: CGPoint(x: 97.5, y: 24.5)); rim.addLine(to: CGPoint(x: 102, y: 24.5)); rim.closeSubpath()
        c.addPath(rim); c.strokePath(); c.restoreGState()
        label(c, "MEDKIT", x: 7, y: 42, v: v(205))
    default: // an upright energy drink can: tapered top, a rim, a pull tab, a bolt on its side
        let cx: CGFloat = 132, w: CGFloat = 24, top: CGFloat = 9, bot: CGFloat = 41
        let can = CGMutablePath()
        can.move(to: CGPoint(x: cx - w / 2, y: top + 4))
        can.addLine(to: CGPoint(x: cx - w / 2 + 3.5, y: top))          // the shoulder, in
        can.addLine(to: CGPoint(x: cx + w / 2 - 3.5, y: top))
        can.addLine(to: CGPoint(x: cx + w / 2, y: top + 4))
        can.addLine(to: CGPoint(x: cx + w / 2, y: bot - 3))
        can.addQuadCurve(to: CGPoint(x: cx + w / 2 - 3, y: bot), control: CGPoint(x: cx + w / 2, y: bot))
        can.addLine(to: CGPoint(x: cx - w / 2 + 3, y: bot))
        can.addQuadCurve(to: CGPoint(x: cx - w / 2, y: bot - 3), control: CGPoint(x: cx - w / 2, y: bot))
        can.closeSubpath()
        // shaded left to right like a cylinder
        c.saveGState(); c.addPath(can); c.clip()
        let grad = CGGradient(colorsSpace: CGColorSpaceCreateDeviceGray(), colors: [CGColor(gray: g(v(120)), alpha: 1), CGColor(gray: g(v(235)), alpha: 1), CGColor(gray: g(v(95)), alpha: 1)] as CFArray, locations: [0, 0.35, 1])!
        c.drawLinearGradient(grad, start: CGPoint(x: cx - w / 2, y: 0), end: CGPoint(x: cx + w / 2, y: 0), options: [])
        c.restoreGState()
        c.addPath(can); c.setStrokeColor(gray: g(v(240)), alpha: 1); c.setLineWidth(1.4); c.strokePath()
        // the lid's rim and the bottom rim
        let lid = CGPath(roundedRect: CGRect(x: cx - w / 2 + 3, y: top - 3, width: w - 6, height: 3.5), cornerWidth: 1.5, cornerHeight: 1.5, transform: nil)
        shaded(c, lid, top: v(250), bottom: v(170), edge: v(250), lw: 1)
        c.setStrokeColor(gray: g(v(85)), alpha: 1); c.setLineWidth(1)
        c.move(to: CGPoint(x: cx - w / 2 + 0.5, y: top + 4.5)); c.addLine(to: CGPoint(x: cx + w / 2 - 0.5, y: top + 4.5))
        c.move(to: CGPoint(x: cx - w / 2 + 0.5, y: bot - 4)); c.addLine(to: CGPoint(x: cx + w / 2 - 0.5, y: bot - 4))
        c.strokePath()
        // the pull tab on the lid
        let tab = CGMutablePath()
        tab.addRoundedRect(in: CGRect(x: cx - 1, y: top - 6.5, width: 7, height: 4), cornerWidth: 1.5, cornerHeight: 1.5)
        tab.addEllipse(in: CGRect(x: cx + 2.5, y: top - 5.5, width: 2, height: 2))
        c.saveGState(); c.addPath(tab); c.setFillColor(gray: g(v(240)), alpha: 1); c.fillPath(using: .evenOdd); c.restoreGState()
        // the bolt logo
        let bolt = CGMutablePath()
        bolt.move(to: CGPoint(x: cx + 3, y: 16)); bolt.addLine(to: CGPoint(x: cx - 5, y: 27)); bolt.addLine(to: CGPoint(x: cx, y: 27))
        bolt.addLine(to: CGPoint(x: cx - 3, y: 35)); bolt.addLine(to: CGPoint(x: cx + 5, y: 24)); bolt.addLine(to: CGPoint(x: cx + 0.5, y: 24)); bolt.closeSubpath()
        c.saveGState(); c.setShadow(offset: .zero, blur: 0, color: nil)
        c.addPath(bolt); c.setFillColor(gray: g(v(45)), alpha: 1); c.fillPath()
        c.addPath(bolt); c.setStrokeColor(gray: g(v(250)), alpha: 1); c.setLineWidth(0.9); c.strokePath(); c.restoreGState()
        label(c, "ENERGY DRINK", x: 7, y: 42, v: v(205))
    }
    c.restoreGState()
}

// 24x24 ammo-counter icons (like CS's grenade/bullet icons: bright, simple)
func ammo(_ c: CGContext, ox: CGFloat, oy: CGFloat, k: Int) {
    c.saveGState(); c.translateBy(x: ox, y: oy)
    switch k {
    case 0:
        let roll = CGPath(roundedRect: CGRect(x: 3, y: 6, width: 14, height: 13), cornerWidth: 2, cornerHeight: 2, transform: nil)
        shaded(c, roll, top: 230, bottom: 150, edge: 245, lw: 1)
        let face = CGPath(ellipseIn: CGRect(x: 13, y: 6, width: 8, height: 13), transform: nil)
        shaded(c, face, top: 250, bottom: 180, edge: 255, lw: 1)
        c.setFillColor(gray: g(60), alpha: 1); c.fillEllipse(in: CGRect(x: 16, y: 11, width: 2.5, height: 3.5))
    case 1:
        let box = CGPath(roundedRect: CGRect(x: 2, y: 6, width: 20, height: 15), cornerWidth: 2.5, cornerHeight: 2.5, transform: nil)
        shaded(c, box, top: 240, bottom: 160, edge: 255, lw: 1)
        c.setFillColor(gray: g(200), alpha: 1); c.fill(CGRect(x: 8, y: 3, width: 8, height: 3))
        c.setFillColor(gray: g(40), alpha: 1)
        c.fill(CGRect(x: 10.5, y: 8.5, width: 3, height: 10)); c.fill(CGRect(x: 7, y: 12, width: 10, height: 3))
    default:
        let can = CGMutablePath()
        can.move(to: CGPoint(x: 6, y: 6)); can.addLine(to: CGPoint(x: 8.5, y: 3)); can.addLine(to: CGPoint(x: 15.5, y: 3)); can.addLine(to: CGPoint(x: 18, y: 6))
        can.addLine(to: CGPoint(x: 18, y: 21)); can.addLine(to: CGPoint(x: 6, y: 21)); can.closeSubpath()
        shaded(c, can, top: 240, bottom: 160, edge: 255, lw: 1)
        c.setFillColor(gray: g(255), alpha: 1); c.fill(CGRect(x: 10, y: 1, width: 5, height: 2))
        let bolt = CGMutablePath()
        bolt.move(to: CGPoint(x: 14, y: 8)); bolt.addLine(to: CGPoint(x: 8.5, y: 15)); bolt.addLine(to: CGPoint(x: 12, y: 15))
        bolt.addLine(to: CGPoint(x: 10, y: 20)); bolt.addLine(to: CGPoint(x: 15.5, y: 13)); bolt.addLine(to: CGPoint(x: 12, y: 13)); bolt.closeSubpath()
        c.addPath(bolt); c.setFillColor(gray: g(40), alpha: 1); c.fillPath()
    }
    c.restoreGState()
}

for (name, sel) in [("lsheal1", false), ("lsheal2", true)] {
    let c = makeCtx()
    for k in 0..<3 { cell(c, ox: 0, oy: CGFloat(k * 45), k: k, sel: sel) }
    if !sel { for k in 0..<3 { ammo(c, ox: 176, oy: CGFloat(k * 24), k: k) } }
    let data = c.data!.assumingMemoryBound(to: UInt8.self)
    try! Data(bytes: data, count: W * H).write(to: URL(fileURLWithPath: name + ".raw"))
}
