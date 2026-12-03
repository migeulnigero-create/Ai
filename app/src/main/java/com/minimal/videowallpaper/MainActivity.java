package com.minimal.videowallpaper;

import android.app.Activity;
import android.app.WallpaperManager;
import android.content.ComponentName;
import android.content.Intent;
import android.content.SharedPreferences;
import android.graphics.Color;
import android.net.Uri;
import android.os.Bundle;
import android.view.Gravity;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.TextView;
import android.widget.Toast;

public class MainActivity extends Activity {

    private static final int REQ_PICK_VIDEO = 1001;
    public static final String PREFS_NAME = "video_wp_prefs";
    public static final String KEY_VIDEO_URI = "video_uri";
    public static final String ACTION_VIDEO_CHANGED = "com.minimal.videowallpaper.VIDEO_CHANGED";

    private TextView statusText;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);

        LinearLayout root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);
        root.setGravity(Gravity.CENTER);
        root.setBackgroundColor(Color.parseColor("#121212"));
        int pad = (int) (24 * getResources().getDisplayMetrics().density);
        root.setPadding(pad, pad, pad, pad);

        TextView title = new TextView(this);
        title.setText("Mini Video Duvar Kağıdı");
        title.setTextColor(Color.WHITE);
        title.setTextSize(22f);
        title.setGravity(Gravity.CENTER);
        root.addView(title);

        statusText = new TextView(this);
        statusText.setTextColor(Color.parseColor("#AAAAAA"));
        statusText.setTextSize(14f);
        statusText.setGravity(Gravity.CENTER);
        statusText.setPadding(0, pad / 2, 0, pad);
        root.addView(statusText);

        Button pickBtn = new Button(this);
        pickBtn.setText("1. Video Seç");
        pickBtn.setOnClickListener(v -> openVideoPicker());
        root.addView(pickBtn);

        Button applyBtn = new Button(this);
        applyBtn.setText("2. Duvar Kağıdı Olarak Ayarla");
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.WRAP_CONTENT,
                LinearLayout.LayoutParams.WRAP_CONTENT
        );
        lp.topMargin = pad / 2;
        applyBtn.setLayoutParams(lp);
        applyBtn.setOnClickListener(v -> applyWallpaper());
        root.addView(applyBtn);

        setContentView(root);
        updateStatus();
    }

    private void openVideoPicker() {
        Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT);
        intent.addCategory(Intent.CATEGORY_OPENABLE);
        intent.setType("video/*");
        intent.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION);
        startActivityForResult(intent, REQ_PICK_VIDEO);
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        if (requestCode == REQ_PICK_VIDEO && resultCode == RESULT_OK && data != null && data.getData() != null) {
            Uri uri = data.getData();
            try {
                getContentResolver().takePersistableUriPermission(
                        uri, Intent.FLAG_GRANT_READ_URI_PERMISSION
                );
            } catch (SecurityException ignored) {
            }

            SharedPreferences prefs = getSharedPreferences(PREFS_NAME, MODE_PRIVATE);
            prefs.edit().putString(KEY_VIDEO_URI, uri.toString()).apply();

            sendBroadcast(new Intent(ACTION_VIDEO_CHANGED).setPackage(getPackageName()));
            updateStatus();
            Toast.makeText(this, "Video seçildi!", Toast.LENGTH_SHORT).show();
        }
    }

    private void applyWallpaper() {
        SharedPreferences prefs = getSharedPreferences(PREFS_NAME, MODE_PRIVATE);
        if (prefs.getString(KEY_VIDEO_URI, null) == null) {
            Toast.makeText(this, "Önce bir video seçin.", Toast.LENGTH_SHORT).show();
            return;
        }
        Intent intent = new Intent(WallpaperManager.ACTION_CHANGE_LIVE_WALLPAPER);
        intent.putExtra(
                WallpaperManager.EXTRA_LIVE_WALLPAPER_COMPONENT,
                new ComponentName(this, VideoWallpaperService.class)
        );
        startActivity(intent);
    }

    private void updateStatus() {
        String uri = getSharedPreferences(PREFS_NAME, MODE_PRIVATE).getString(KEY_VIDEO_URI, null);
        statusText.setText(uri == null ? "Henüz video seçilmedi" : "Video hazır. Şimdi duvar kağıdı yapabilirsiniz.");
    }
}
