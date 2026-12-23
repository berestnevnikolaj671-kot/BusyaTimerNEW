package org.busya.timer;

import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.Typeface;

/**
 * Rasterizes UTF-8 text (including Cyrillic, CJK, Armenian, Georgian, Hebrew,
 * emojis, and flag glyphs) using Android system fonts for the Rust OpenGL ES 2.0 UI.
 */
public final class TextRenderer {
    private TextRenderer() {}

    private static Paint createPaint(float sizePx, int argbColor, int weight) {
        Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG | Paint.SUBPIXEL_TEXT_FLAG);
        paint.setTextSize(Math.max(8f, sizePx));
        paint.setColor(argbColor);
        paint.setFontFeatureSettings("tnum");
        Typeface tf;
        if (weight >= 600) {
            tf = Typeface.create(Typeface.SANS_SERIF, Typeface.BOLD);
        } else if (weight <= 300) {
            tf = Typeface.create("sans-serif-light", Typeface.NORMAL);
        } else {
            tf = Typeface.create(Typeface.SANS_SERIF, Typeface.NORMAL);
        }
        paint.setTypeface(tf);
        return paint;
    }

    public static int measureTextWidth(String text, float sizePx, int weight) {
        if (text == null || text.isEmpty()) return 0;
        Paint paint = createPaint(sizePx, Color.WHITE, weight);
        return (int) Math.ceil(paint.measureText(text));
    }

    /**
     * Returns an int[] where:
     *   out[0] = width (px)
     *   out[1] = height (px)
     *   out[2..] = RGBA pixels packed as 0xAABBGGRR (little-endian GL_RGBA bytes)
     */
    public static int[] renderTextRgba(String text, float sizePx, int argbColor, int weight, int align) {
        if (text == null || text.isEmpty()) {
            return new int[]{1, 1, 0};
        }
        Paint paint = createPaint(sizePx, argbColor, weight);
        Paint.FontMetrics fm = paint.getFontMetrics();
        int pad = 4;
        int w = Math.max(1, (int) Math.ceil(paint.measureText(text)) + pad * 2);
        int h = Math.max(1, (int) Math.ceil(fm.descent - fm.ascent) + pad * 2);

        // Clamp texture dimensions to keep GPU memory safe on huge strings
        if (w > 2048) w = 2048;
        if (h > 512) h = 512;

        Bitmap bmp = Bitmap.createBitmap(w, h, Bitmap.Config.ARGB_8888);
        Canvas canvas = new Canvas(bmp);
        canvas.drawColor(Color.TRANSPARENT);

        float x = pad;
        if (align == 1) {
            paint.setTextAlign(Paint.Align.CENTER);
            x = w * 0.5f;
        } else if (align == 2) {
            paint.setTextAlign(Paint.Align.RIGHT);
            x = w - pad;
        }
        float baseline = pad - fm.ascent;
        canvas.drawText(text, x, baseline, paint);

        int count = w * h;
        int[] argb = new int[count];
        bmp.getPixels(argb, 0, w, 0, 0, w, h);
        bmp.recycle();

        int[] out = new int[count + 2];
        out[0] = w;
        out[1] = h;
        // Convert ARGB (Android) -> ABGR int (little-endian RGBA bytes for OpenGL GL_RGBA)
        for (int i = 0; i < count; i++) {
            int p = argb[i];
            int a = (p >>> 24) & 0xFF;
            int r = (p >>> 16) & 0xFF;
            int g = (p >>> 8) & 0xFF;
            int b = p & 0xFF;
            out[i + 2] = (a << 24) | (b << 16) | (g << 8) | r;
        }
        return out;
    }
}
