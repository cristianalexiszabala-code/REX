// Juego de mentira: fondo que se mueve, palanca y tres botones. Escribe cada dedo en el logcat.
package com.cazu.prueba;
import android.app.Activity; import android.content.Context; import android.graphics.*; import android.os.Bundle; import android.util.Log; import android.view.*;
public class Juego extends Activity {
  @Override protected void onCreate(Bundle b) { super.onCreate(b); setContentView(new V(this)); }
  static class V extends View {
    final Paint p = new Paint(Paint.ANTI_ALIAS_FLAG); int n;
    V(Context c) { super(c); }
    void circulo(Canvas c, float x, float y, float r) {
      float h = getHeight(); p.setStyle(Paint.Style.FILL); p.setColor(0x55ffffff); c.drawCircle(x * getWidth(), y * h, r * h, p);
      p.setStyle(Paint.Style.STROKE); p.setStrokeWidth(6); p.setColor(0xbbffffff); c.drawCircle(x * getWidth(), y * h, r * h, p);
    }
    @Override protected void onDraw(Canvas c) {
      n++; p.setStyle(Paint.Style.FILL);
      for (int y = 0; y < getHeight(); y += 90) for (int x = -300; x < getWidth(); x += 110) { p.setColor(Color.rgb(40 + (x * 7 + y) % 60 & 63, 70 + (x + y * 3) % 50 & 127, 60)); c.drawRect(x + n * 2 % 220, y, x + n * 2 % 220 + 100, y + 80, p); }
      circulo(c, .15f, .75f, .15f); circulo(c, .15f, .75f, .06f); circulo(c, .88f, .8f, .1f); circulo(c, .78f, .88f, .06f); circulo(c, .9f, .55f, .06f);
      postInvalidateDelayed(33);
    }
    @Override public boolean onTouchEvent(MotionEvent e) {
      StringBuilder s = new StringBuilder(MotionEvent.actionToString(e.getAction()));
      for (int i = 0; i < e.getPointerCount(); i++) s.append(String.format(java.util.Locale.US, " [%d %.2f %.2f]", e.getPointerId(i), e.getX(i) / getWidth(), e.getY(i) / getHeight()));
      Log.i("REXJUEGO", s.toString()); return true;
    }
  }
}
