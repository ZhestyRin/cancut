package id.cancut.app;

import android.app.Activity;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Intent;
import android.graphics.Insets;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.os.Build;
import android.os.Bundle;
import android.view.View;
import android.view.WindowInsets;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import android.widget.Toast;
import java.io.File;
import java.io.RandomAccessFile;
import java.nio.charset.StandardCharsets;

/**
 * Tampil setelah CanCut crash, sebelum grafisnya dimulai lagi. Berjalan di proses sendiri dan hanya
 * memakai tampilan bawaan Android, supaya tetap bisa dibuka di HP yang driver grafisnya bermasalah.
 */
public class Pulih extends Activity {
    private static final int LATAR = 0xFF0E0F12, KOTAK = 0xFF1A1B1E, TEKS = 0xFFEDEEF0, REDUP = 0xFF9A9EA6, AKSEN = 0xFF2CC6D4;
    /** Bagian akhir log yang ditampilkan dan disalin. */
    private static final int PANJANG = 24 << 10;

    @Override
    protected void onCreate(Bundle b) {
        super.onCreate(b);
        String pesan = getIntent().getStringExtra("pesan");
        String log = log();
        LinearLayout k = new LinearLayout(this);
        k.setOrientation(LinearLayout.VERTICAL);
        k.setBackgroundColor(LATAR);
        int j = dp(20);
        k.setPadding(j, j, j, j);
        k.setOnApplyWindowInsetsListener((v, i) -> {
            if (Build.VERSION.SDK_INT >= 30) {
                Insets n = i.getInsets(WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout());
                v.setPadding(j + n.left, j + n.top, j + n.right, j + n.bottom);
            } else {
                v.setPadding(j + i.getSystemWindowInsetLeft(), j + i.getSystemWindowInsetTop(), j + i.getSystemWindowInsetRight(), j + i.getSystemWindowInsetBottom());
            }
            return i;
        });
        TextView judul = teks("CanCut tertutup mendadak", 20, TEKS);
        judul.setTypeface(Typeface.DEFAULT_BOLD);
        k.addView(judul);
        k.addView(jarak(teks(pesan == null ? "" : pesan, 15, TEKS), 10));
        k.addView(jarak(teks("Log ini membantu kami memperbaikinya. Isinya tipe HP, versi, kartu grafis, dan tempat crash, tanpa isi proyek, nama file, atau API key. Log tidak dikirim otomatis.", 13, REDUP), 10));

        TextView isi = teks(log.isEmpty() ? "Belum ada log." : log, 12, REDUP);
        isi.setTypeface(Typeface.MONOSPACE);
        isi.setTextIsSelectable(true);
        int d = dp(12);
        isi.setPadding(d, d, d, d);
        ScrollView gulir = new ScrollView(this);
        gulir.setBackground(kotak(KOTAK));
        gulir.addView(isi);
        LinearLayout.LayoutParams p = new LinearLayout.LayoutParams(-1, 0, 1);
        p.topMargin = dp(14);
        k.addView(gulir, p);
        // Kejadian terbaru ada di akhir log.
        gulir.post(() -> gulir.scrollTo(0, isi.getHeight()));

        LinearLayout baris = new LinearLayout(this);
        baris.addView(tombol("Salin log", KOTAK, TEKS, v -> {
            getSystemService(ClipboardManager.class).setPrimaryClip(ClipData.newPlainText("Log CanCut", log));
            Toast.makeText(this, "Log disalin", Toast.LENGTH_SHORT).show();
        }), new LinearLayout.LayoutParams(0, dp(48), 1));
        LinearLayout.LayoutParams kanan = new LinearLayout.LayoutParams(0, dp(48), 1);
        kanan.leftMargin = dp(10);
        baris.addView(tombol("Bagikan", KOTAK, TEKS, v -> startActivity(Intent.createChooser(new Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, log), "Bagikan log"))), kanan);
        k.addView(jarak(baris, 14));
        LinearLayout.LayoutParams lebar = new LinearLayout.LayoutParams(-1, dp(50));
        lebar.topMargin = dp(10);
        k.addView(tombol("Buka lagi", AKSEN, 0xFF03191C, v -> {
            startActivity(new Intent(this, Utama.class).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK));
            finish();
        }), lebar);
        setContentView(k);
    }

    private String log() {
        try (RandomAccessFile f = new RandomAccessFile(new File(getFilesDir(), "log/crash.log"), "r")) {
            long awal = Math.max(0, f.length() - PANJANG);
            f.seek(awal);
            byte[] b = new byte[(int) (f.length() - awal)];
            f.readFully(b);
            String s = new String(b, StandardCharsets.UTF_8);
            // Baris pertama mungkin terpotong.
            return awal > 0 ? s.substring(s.indexOf('\n') + 1) : s;
        } catch (Exception e) {
            return "";
        }
    }

    private int dp(int v) {
        return Math.round(v * getResources().getDisplayMetrics().density);
    }

    private TextView teks(String s, int ukuran, int warna) {
        TextView t = new TextView(this);
        t.setText(s);
        t.setTextSize(ukuran);
        t.setTextColor(warna);
        return t;
    }

    private View jarak(View v, int atas) {
        LinearLayout.LayoutParams p = new LinearLayout.LayoutParams(-1, -2);
        p.topMargin = dp(atas);
        v.setLayoutParams(p);
        return v;
    }

    private GradientDrawable kotak(int warna) {
        GradientDrawable g = new GradientDrawable();
        g.setColor(warna);
        g.setCornerRadius(dp(10));
        return g;
    }

    private Button tombol(String s, int warna, int tulisan, View.OnClickListener f) {
        Button t = new Button(this);
        t.setText(s);
        t.setAllCaps(false);
        t.setTextColor(tulisan);
        t.setBackground(kotak(warna));
        t.setStateListAnimator(null);
        t.setOnClickListener(f);
        return t;
    }
}
