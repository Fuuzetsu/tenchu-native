package org.tenchu.nativeport;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.Intent;
import android.database.Cursor;
import android.net.Uri;
import android.os.Bundle;
import android.provider.DocumentsContract;
import android.widget.*;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.StandardCopyOption;
import java.util.*;
import java.util.concurrent.CompletableFuture;
import org.json.JSONArray;
import org.json.JSONObject;

public final class LauncherActivity extends Activity {
  private static final String LIBRARY_ERROR;

  static {
    String error = null;
    try {
      System.loadLibrary("tenchu_pc");
    } catch (LinkageError e) {
      error = e.toString();
    }
    LIBRARY_ERROR = error;
  }

  private static native String[] prepareDisc(String root, String path, boolean tenchu2) throws IOException;

  private static native String discStorage(String root, String operation, String argument)
      throws IOException;

  private static native String[] discFiles(String path) throws IOException;

  private static native String prepareArtwork(String root, String path);

  private static native String crashReport(String root, boolean latest);

  private static native String[] startupGames(String root);

  private boolean starting;
  private String pendingCrash;
  private LinearLayout content;
  private TextView status;
  private boolean busy;
  private static final int DISC = 10, TENCHU2 = 12, DISC_ARCHIVE = 14, TENCHU2_ARCHIVE = 15;
  private static final int STARTUP_REPORT = 16, CRASH_REPORT = 18;

  private enum Artwork {
    GAISEN(11, "Shinobi Gaisen", "tenchu-hd.tar.zst"),
    TENCHU2(13, "Tenchu 2", "tenchu2-hd.tar.zst"),
    DARKNESS(17, "Return from Darkness", "tenchu-rfd-hd.tar.zst"),
    KURENAI(19, "Tenchu Kurenai", "tenchu-kurenai-hd.tar.zst"),
    TAIZEN(20, "Shinobi Taizen", "tenchu-taizen-hd.tar.zst");

    final int request;
    final String title, archive;

    Artwork(int request, String title, String archive) {
      this.request = request;
      this.title = title;
      this.archive = archive;
    }
  }

  @Override
  public void onCreate(Bundle state) {
    super.onCreate(state);
    if (state != null) pendingCrash = state.getString("pendingCrash");
    ScrollView scroll = new ScrollView(this);
    content = new LinearLayout(this);
    content.setOrientation(LinearLayout.VERTICAL);
    int pad = dp(24);
    content.setPadding(pad, pad, pad, pad);
    scroll.addView(content);
    setContentView(scroll);
    label("Tenchu Native", 26);
    label(
        "Choose one game and import its disc. Shinobi Gaisen (SLPS-019.01), Japanese Tenchu 2 (SLPS-030.40), Return from Darkness (Xbox), Tenchu Kurenai (PS2 Japan, SLPS-25384) and Shinobi Taizen (PSP Japan, ULJS-00018) each work on their own.",
        16);
    status = label("", 16);
    button("Play Shinobi Gaisen", () -> play("disc-path"));
    button("Play Tenchu 2", () -> play("tenchu2-japan-path"));
    button("Play Return from Darkness", () -> play("darkness-path"));
    button("Play Shinobi Taizen", () -> play("taizen-path"));
    button("Play Tenchu Kurenai", () -> play("kurenai-path"));
    button("Import Shinobi Gaisen…", () -> chooseDisc(false));
    button("Import Tenchu 2, PS2, PSP, Xbox or another disc…", () -> chooseDisc(true));
    button("Manage discs…", this::manageDiscs);
    label("HD artwork", 20);
    label("Choose an archive below, or open Settings → Visual assets in a game to download its pack.", 16);
    for (Artwork pack : Artwork.values()) {
      button(
          "Import " + pack.title + " HD artwork (.tar.zst)…",
          () -> startActivityForResult(
              new Intent(Intent.ACTION_OPEN_DOCUMENT).setType("*/*")
                  .addCategory(Intent.CATEGORY_OPENABLE), pack.request));
    }
    label("Tools", 20);
    button("Graphics compatibility…", this::graphicsBackend);
    button("Startup/crash report…", this::startupReport);
    label(
        "Touch: hold Move and tap actions with another finger. Settings opens the F1 menu. Pause"
            + " and Back are always on screen. Camera-relative controls add a right camera stick."
            + " Importing copies files into this app; your originals are unchanged.",
        16);
    refresh();
    starting = state == null && !getIntent().getBooleanExtra("import-tenchu2", false);
    if (state == null && getIntent().getBooleanExtra("import-tenchu2", false)) {
      chooseDisc(true);
    }
  }

  @Override
  public void onUserInteraction() {
    super.onUserInteraction();
    starting = false;
  }

  @Override
  public void onPause() {
    starting = false;
    super.onPause();
  }

  private void startGame(String[] games) {
    if (games.length == 0) return;
    if (games.length == 1) {
      play(games[0]);
      return;
    }
    String[] names = new String[games.length];
    for (int i = 0; i < games.length; ++i) {
      switch (games[i]) {
        case "disc-path": names[i] = "Shinobi Gaisen"; break;
        case "tenchu2-japan-path": names[i] = "Tenchu 2"; break;
        case "taizen-path": names[i] = "Shinobi Taizen"; break;
        case "kurenai-path": names[i] = "Tenchu Kurenai"; break;
        case "darkness-path": names[i] = "Return from Darkness"; break;
        default: return;
      }
    }
    new AlertDialog.Builder(this)
        .setTitle("Choose a game")
        .setItems(names, (dialog, index) -> play(games[index]))
        .setNegativeButton("Stay in launcher", null)
        .show();
  }

  private void play(String game) {
    if (LIBRARY_ERROR != null) {
      status.setText("Cannot load the game: " + LIBRARY_ERROR);
      return;
    }
    if (!new File(getFilesDir(), game + ".txt").isFile()) {
      chooseDisc(!game.equals("disc-path"));
      return;
    }
    startActivity(
        new Intent(this, GameActivity.class)
            .putExtra("game", game)
            .putExtra("RECOMPLAUNCHER", getIntent().getStringExtra("RECOMPLAUNCHER"))
            .addFlags(Intent.FLAG_ACTIVITY_REORDER_TO_FRONT | Intent.FLAG_ACTIVITY_SINGLE_TOP));
  }

  private void manageDiscs() {
    android.app.ActivityManager manager = getSystemService(android.app.ActivityManager.class);
    List<android.app.ActivityManager.RunningAppProcessInfo> processes =
        manager.getRunningAppProcesses();
    if (processes != null) {
      for (android.app.ActivityManager.RunningAppProcessInfo p : processes) {
        if (p.processName.equals(getPackageName() + ":game")) {
          status.setText("Close the game first or use Quick → Connect another disc → Manage discs.");
          return;
        }
      }
    }
    work(
        "Checking disc storage",
        () -> {
          String root = getFilesDir().getAbsolutePath();
          JSONArray entries = new JSONArray(discStorage(root, "list", ""));
          String[] labels = new String[entries.length()];
          JSONObject[] discs = new JSONObject[entries.length()];
          for (int i = 0; i < entries.length(); i++) {
            JSONObject entry = entries.getJSONObject(i);
            String size = android.text.format.Formatter.formatFileSize(this, entry.getLong("bytes"));
            labels[i] = entry.getString("name") + " · " + size;
            discs[i] = entry;
          }
          runOnUiThread(
              () -> {
                AlertDialog.Builder dialog =
                    new AlertDialog.Builder(this)
                        .setTitle("Manage discs")
                        .setNegativeButton("Close", null);
                if (labels.length == 0) dialog.setMessage("No imported discs or unused files.");
                else dialog.setItems(labels, (d, i) -> confirmRemoval(labels[i], discs[i]));
                dialog.show();
              });
        });
  }

  private void confirmRemoval(String label, JSONObject disc) {
    String details =
        disc.isNull("path")
            ? "Clear leftover imports and unpacked files that no connected game uses?"
            : "Forget this disc and delete its private copies and unpacked files?\n\n"
                + disc.optString("path");
    if (disc.optString("name").equals("Shinobi Gaisen")) {
      details += "\n\nYou can still play other imported games. To play Shinobi Gaisen again, reimport its disc.";
    }
    new AlertDialog.Builder(this)
        .setTitle(label)
        .setMessage(details + "\n\nYour original files, saves, settings and HD artwork are kept.")
        .setNegativeButton("Cancel", null)
        .setPositiveButton(
            "Remove",
            (d, i) ->
                work(
                    "Removing disc files",
                    () -> {
                      discStorage(getFilesDir().getAbsolutePath(), "remove", disc.toString());
                      runOnUiThread(
                          () -> Toast.makeText(this, "Removed " + label, Toast.LENGTH_LONG).show());
                    }))
        .show();
  }

  private void chooseDisc(boolean tenchu2) {
    new AlertDialog.Builder(this)
        .setTitle(tenchu2 ? "Connect another game / resource disc" : "Import Shinobi Gaisen")
        .setItems(new String[] {"CUE/BIN folder", tenchu2 ? "CHD, ISO, XISO or ZIP/TAR archive" : "CHD or ZIP/TAR archive"},
            (dialog, index) -> {
              if (index == 0) {
                status.setText("Choose a subfolder containing one CUE and its BIN files.");
                startActivityForResult(new Intent(Intent.ACTION_OPEN_DOCUMENT_TREE), tenchu2 ? TENCHU2 : DISC);
              } else {
                startActivityForResult(new Intent(Intent.ACTION_OPEN_DOCUMENT).setType("*/*")
                    .addCategory(Intent.CATEGORY_OPENABLE), tenchu2 ? TENCHU2_ARCHIVE : DISC_ARCHIVE);
              }
            })
        .setOnCancelListener(dialog -> {
          if (getIntent().getBooleanExtra("import-tenchu2", false)) finish();
        }).show();
  }

  private void startupReport() {
    new AlertDialog.Builder(this)
        .setTitle("Startup/crash report")
        .setItems(new String[] {"Save startup report…", "Copy startup report text", "Save latest game crash report…"},
            (dialog, index) -> {
              if (index == 0) {
                startActivityForResult(
                    new Intent(Intent.ACTION_CREATE_DOCUMENT)
                        .setType("application/json")
                        .addCategory(Intent.CATEGORY_OPENABLE)
                        .putExtra(Intent.EXTRA_TITLE, "tenchu-startup-report.json"),
                    STARTUP_REPORT);
              } else if (index == 1) {
                StartupReport.copy(this, LIBRARY_ERROR);
              } else {
                checkCrash(true);
              }
            }).show();
  }

  @Override
  public void onResume() {
    super.onResume();
    if (!busy) refresh();
    if (pendingCrash == null && !getIntent().getBooleanExtra("import-tenchu2", false))
      checkCrash(false);
  }

  @Override
  public void onSaveInstanceState(Bundle state) {
    state.putString("pendingCrash", pendingCrash);
    super.onSaveInstanceState(state);
  }

  private void checkCrash(boolean latest) {
    if (LIBRARY_ERROR != null) return;
    boolean launch = starting && !latest;
    new Thread(() -> {
      String root = getFilesDir().getAbsolutePath();
      String path = crashReport(root, latest);
      String[] games = launch && path == null ? startupGames(root) : null;
      runOnUiThread(() -> {
        if (isFinishing() || isDestroyed()) return;
        boolean shouldLaunch = starting && !busy && games != null;
        starting = false;
        if (path == null) {
          if (shouldLaunch) startGame(games);
          if (latest) Toast.makeText(this, "No game crash reports found", Toast.LENGTH_SHORT).show();
          return;
        }
        new AlertDialog.Builder(this)
            .setTitle(latest ? "Latest crash report" : "Tenchu Native ended unexpectedly")
            .setMessage("Report saved to\n" + path
                + "\n\nPlease save a copy and send it to the developer with a description of what happened. It includes settings and recent gameplay inputs. Review it before sharing. Nothing has been uploaded.")
            .setPositiveButton("Save a copy…", (dialog, which) -> {
              pendingCrash = path;
              startActivityForResult(
                  new Intent(Intent.ACTION_CREATE_DOCUMENT)
                      .setType("application/gzip")
                      .addCategory(Intent.CATEGORY_OPENABLE)
                      .putExtra(Intent.EXTRA_TITLE, new File(path).getName()), CRASH_REPORT);
            })
            .setNegativeButton("Close", null).show();
      });
    }, "crash-recovery").start();
  }

  private void refresh() {
    if (LIBRARY_ERROR != null) {
      status.setText("Cannot load the game: " + LIBRARY_ERROR);
      return;
    }
    StringBuilder summary = new StringBuilder();
    if (new File(getFilesDir(), "disc-path.txt").isFile())
      summary.append("Shinobi Gaisen imported. ");
    if (new File(getFilesDir(), "tenchu2-japan-path.txt").isFile())
      summary.append("Tenchu 2 (Japan) imported. ");
    if (new File(getFilesDir(), "tenchu2-europe-path.txt").isFile())
      summary.append("European Tenchu 2 resources imported. The campaign needs the Japanese disc. ");
    if (new File(getFilesDir(), "darkness-path.txt").isFile())
      summary.append("Return from Darkness imported. ");
    if (new File(getFilesDir(), "kurenai-path.txt").isFile())
      summary.append("Tenchu Kurenai imported. ");
    if (new File(getFilesDir(), "taizen-path.txt").isFile())
      summary.append("Shinobi Taizen imported. ");
    if (new File(getFilesDir(), "assassins-path.txt").isFile())
      summary.append("Time of the Assassins languages imported. ");
    for (Artwork pack : Artwork.values()) {
      if (new File(getFilesDir(), pack.archive).isFile())
        summary.append(pack.title).append(" HD artwork installed. ");
    }
    status.setText(summary.toString().trim());
  }

  private void graphicsBackend() {
    File path = new File(getFilesDir(), "graphics-backend.txt");
    String[] values = {"auto", "vulkan", "opengl"};
    String selected = "auto";
    try {
      if (path.isFile())
        selected = new String(Files.readAllBytes(path.toPath()), StandardCharsets.UTF_8).trim();
    } catch (IOException e) {
      status.setText(e.toString());
    }
    int initial = Math.max(0, Arrays.asList(values).indexOf(selected));
    new AlertDialog.Builder(this)
        .setTitle("Graphics backend — next game start")
        .setSingleChoiceItems(
            new String[] {"Automatic (default)", "Vulkan", "OpenGL ES (compatibility)"},
            initial,
            (dialog, index) -> {
              try {
                Files.write(path.toPath(), values[index].getBytes(StandardCharsets.UTF_8));
                status.setText(
                    "Backend saved. Close and reopen the game to apply. OpenGL ES can help with"
                        + " older Vulkan drivers; some advanced effects are limited.");
              } catch (IOException e) {
                status.setText(e.toString());
              }
              dialog.dismiss();
            })
        .setNegativeButton("Cancel", null)
        .show();
  }

  private int dp(int n) {
    return Math.round(n * getResources().getDisplayMetrics().density);
  }

  private TextView label(String text, int size) {
    TextView v = new TextView(this);
    v.setText(text);
    v.setTextSize(size);
    v.setPadding(0, dp(6), 0, dp(6));
    content.addView(v);
    return v;
  }

  private void button(String text, Runnable action) {
    Button b = new Button(this);
    b.setText(text);
    b.setOnClickListener(
        v -> {
          if (!busy) action.run();
        });
    content.addView(b);
  }

  private interface Job {
    void run() throws Exception;
  }

  private void work(Job job) {
    work("Importing", job);
  }

  private void work(String operation, Job job) {
    if (LIBRARY_ERROR != null) {
      status.setText("Cannot load the game: " + LIBRARY_ERROR);
      return;
    }
    busy = true;
    status.setText(operation + "… Keep this screen open. Large files can take a little while.");
    new Thread(
            () -> {
              String error = null;
              try {
                job.run();
              } catch (Exception e) {
                android.util.Log.e("TenchuImport", operation + " failed", e);
                error = e.getMessage() == null ? e.toString() : e.getMessage();
              }
              final String message = error;
              runOnUiThread(
                  () -> {
                    busy = false;
                    if (message == null) {
                      refresh();
                      if (getIntent().getBooleanExtra("import-tenchu2", false)) {
                        setResult(RESULT_OK);
                        finish();
                      }
                    } else
                      new AlertDialog.Builder(this)
                          .setTitle(operation + " failed")
                          .setMessage(message)
                          .setNeutralButton(
                              "Copy error",
                              (d, w) ->
                                  getSystemService(android.content.ClipboardManager.class)
                                      .setPrimaryClip(
                                          android.content.ClipData.newPlainText(
                                              "Tenchu error", message)))
                          .setPositiveButton("OK", null)
                          .setOnDismissListener(d -> refresh())
                          .show();
                  });
            },
            "tenchu-import")
        .start();
  }

  @Override
  public void onActivityResult(int request, int result, Intent data) {
    super.onActivityResult(request, result, data);
    if (request == CRASH_REPORT) {
      String path = pendingCrash;
      pendingCrash = null;
      if (path != null && result == RESULT_OK && data != null && data.getData() != null)
        work("Saving crash report", () -> {
          try (OutputStream out = getContentResolver().openOutputStream(data.getData())) {
            if (out == null) throw new IOException("Cannot open destination");
            Files.copy(new File(path).toPath(), out);
          }
        });
      return;
    }
    if (result != RESULT_OK || data == null || data.getData() == null) {
      if ((request == TENCHU2 || request == TENCHU2_ARCHIVE) && getIntent().getBooleanExtra("import-tenchu2", false)) finish();
      return;
    }
    Uri uri = data.getData();
    if (request == STARTUP_REPORT) StartupReport.save(this, LIBRARY_ERROR, uri);
    if (request == DISC || request == TENCHU2) work(() -> importDisc(uri, request == TENCHU2));
    if (request == DISC_ARCHIVE || request == TENCHU2_ARCHIVE)
      work(() -> importDiscArchive(uri, request == TENCHU2_ARCHIVE));
    for (Artwork pack : Artwork.values()) {
      if (request == pack.request) {
        work(() -> importArtwork(uri, pack));
        return;
      }
    }
  }

  private void importArtwork(Uri uri, Artwork pack) throws Exception {
    File temporary = new File(getFilesDir(), "artwork-import.tar.zst");
    try {
      copy(uri, temporary, 512L * 1024 * 1024);
      runOnUiThread(() -> status.setText("Checking and unpacking " + pack.title + " artwork…"));
      String error = prepareArtwork(getFilesDir().getAbsolutePath(), temporary.getAbsolutePath());
      if (error != null) throw new IOException(error);
      Files.move(
          temporary.toPath(),
          new File(getFilesDir(), pack.archive).toPath(),
          StandardCopyOption.REPLACE_EXISTING);
    } finally {
      temporary.delete();
    }
  }

  private void importDisc(Uri tree, boolean tenchu2) throws Exception {
    Uri children =
        DocumentsContract.buildChildDocumentsUriUsingTree(
            tree, DocumentsContract.getTreeDocumentId(tree));
    Map<String, Uri> files = new LinkedHashMap<>();
    String cue = null;
    try (Cursor cursor =
        getContentResolver()
            .query(
                children,
                new String[] {
                  DocumentsContract.Document.COLUMN_DOCUMENT_ID,
                  DocumentsContract.Document.COLUMN_DISPLAY_NAME,
                  DocumentsContract.Document.COLUMN_MIME_TYPE
                },
                null,
                null,
                null)) {
      if (cursor == null) throw new IOException("Cannot read this folder");
      while (cursor.moveToNext()) {
        if (DocumentsContract.Document.MIME_TYPE_DIR.equals(cursor.getString(2))) continue;
        String name = cursor.getString(1), lower = name.toLowerCase(Locale.ROOT);
        if (name.contains("/") || name.contains("\\") || name.equals("..")) continue;
        if (lower.endsWith(".cue")) {
          if (cue != null)
            throw new IOException(
                "Choose a folder containing just one CUE file and its BIN files.");
          cue = name;
        }
        if (files.put(name, DocumentsContract.buildDocumentUriUsingTree(tree, cursor.getString(0)))
            != null) throw new IOException("This folder contains duplicate filenames: " + name);
      }
    }
    if (cue == null)
      throw new IOException(
          "No .cue found. Place the CUE and BIN files together in a folder, then select that"
              + " folder.");
    String prefix = tenchu2 ? "tenchu2-disc-" : "disc-";
    File folder = new File(getFilesDir(), prefix + System.currentTimeMillis());
    if (!folder.mkdir()) throw new IOException("Cannot create disc directory");
    boolean complete = false;
    try {
      File disc = new File(folder, cue);
      long total = copy(files.remove(cue), disc, 1024 * 1024);
      String[] references = discFiles(disc.getAbsolutePath());
      Map<String, Uri> tracks = new LinkedHashMap<>();
      for (String name : references) {
        if (name.contains("/") || name.contains("\\") || name.equals("..") || name.equals(cue))
          throw new IOException("CUE track names must be filenames in this folder: " + name);
        if (files.containsKey(name)) tracks.put(name, files.remove(name));
      }
      for (String name : references) {
        if (tracks.containsKey(name)) continue;
        String match = matchingFile(name, files.keySet());
        if (match == null) match = chooseTrack(name, files.keySet());
        tracks.put(name, files.remove(match));
      }
      for (Map.Entry<String, Uri> entry : tracks.entrySet()) {
        String name = entry.getKey();
        runOnUiThread(() -> status.setText("Importing " + name + "…"));
        total += copy(entry.getValue(), new File(folder, name), 1024L * 1024 * 1024 - total);
      }
      runOnUiThread(() -> status.setText("Checking the disc version and game files…"));
      installDisc(disc, tenchu2);
      complete = true;
    } finally {
      if (!complete) remove(folder);
    }
  }

  private void importDiscArchive(Uri uri, boolean tenchu2) throws Exception {
    String name = null;
    try (Cursor cursor = getContentResolver().query(uri,
        new String[] {android.provider.OpenableColumns.DISPLAY_NAME}, null, null, null)) {
      if (cursor != null && cursor.moveToFirst()) name = cursor.getString(0);
    }
    if (name == null || name.contains("/") || name.contains("\\") || name.equals(".."))
      throw new IOException("Cannot read the archive filename");
    String lower = name.toLowerCase(Locale.ROOT);
    boolean image = lower.endsWith(".chd") || (tenchu2 && (lower.endsWith(".iso") || lower.endsWith(".xiso")));
    if (!(image || lower.endsWith(".zip") || lower.endsWith(".tar") || lower.endsWith(".tar.gz")
        || lower.endsWith(".tgz") || lower.endsWith(".tar.xz") || lower.endsWith(".txz")
        || lower.endsWith(".tar.zst") || lower.endsWith(".tzst")))
      throw new IOException(tenchu2 ? "Choose a CHD, ISO, XISO or ZIP/TAR archive" : "Choose a CHD or ZIP/TAR archive");
    String prefix = !image ? "disc-import-" : tenchu2 ? "tenchu2-disc-" : "disc-";
    File folder = new File(getFilesDir(), prefix + System.currentTimeMillis());
    if (!folder.mkdir()) throw new IOException("Cannot create import directory");
    boolean complete = false;
    try {
      File archive = new File(folder, name);
      copy(uri, archive, (tenchu2 ? 8L : 2L) * 1024 * 1024 * 1024);
      runOnUiThread(() -> status.setText(image ? "Checking disc…" : "Unpacking and checking disc…"));
      installDisc(archive, tenchu2);
      complete = true;
    } finally {
      if (!image || !complete) remove(folder);
    }
  }

  private void installDisc(File input, boolean tenchu2) throws Exception {
    String[] prepared = prepareDisc(getFilesDir().getAbsolutePath(), input.getAbsolutePath(), tenchu2);
    String preference = prepared[1];
    File saved = new File(getFilesDir(), preference + ".txt");
    String previous = saved.isFile()
        ? new String(Files.readAllBytes(saved.toPath()), StandardCharsets.UTF_8) : "";
    saveDiscPath(preference, prepared[0]);
    if (tenchu2) {
      saveDiscPath("connected-disc-path", prepared[0]);
      if (preference.startsWith("tenchu2-")) saveDiscPath("tenchu2-path", prepared[0]);
    }
    if (!previous.isEmpty() && !previous.equals(prepared[0])) {
      discStorage(getFilesDir().getAbsolutePath(), "replaced", previous);
    }
    if (prepared[2] != null) {
      runOnUiThread(
          () -> new AlertDialog.Builder(this)
              .setTitle("Return from Darkness connected for resources only")
              .setMessage(prepared[2])
              .setPositiveButton("OK", null)
              .show());
    }
  }

  private void saveDiscPath(String preference, String path) throws IOException {
    File temporary = new File(getFilesDir(), preference + ".tmp");
    Files.write(temporary.toPath(), path.getBytes(StandardCharsets.UTF_8));
    Files.move(temporary.toPath(), new File(getFilesDir(), preference + ".txt").toPath(),
        StandardCopyOption.REPLACE_EXISTING);
  }

  private static String matchingFile(String expected, Set<String> names) {
    // Firefox for Android replaces commas in downloaded filenames with underscores.
    String key = expected.replace(',', '_');
    String match = null;
    for (String name : names) {
      if (!key.equalsIgnoreCase(name.replace(',', '_'))) continue;
      if (match != null) return null;
      match = name;
    }
    return match;
  }

  private String chooseTrack(String expected, Set<String> names) throws Exception {
    if (names.isEmpty())
      throw new IOException(
          "Missing BIN file:\n"
              + expected
              + "\n\nKeep the CUE and all its BIN tracks in one folder.");
    String[] choices = names.toArray(new String[0]);
    CompletableFuture<String> answer = new CompletableFuture<>();
    runOnUiThread(
        () -> {
          TextView title = new TextView(this);
          title.setText("Choose the renamed BIN for:\n" + expected);
          title.setTextSize(18);
          title.setPadding(dp(24), dp(18), dp(24), dp(12));
          new AlertDialog.Builder(this)
              .setCustomTitle(title)
              .setAdapter(
                  new ArrayAdapter<>(this, android.R.layout.simple_list_item_1, choices),
                  (d, index) -> answer.complete(choices[index]))
              .setNegativeButton("Cancel", (d, w) -> answer.complete(null))
              .setOnCancelListener(d -> answer.complete(null))
              .show();
        });
    String choice = answer.get();
    if (choice == null) throw new IOException("Disc import cancelled.");
    return choice;
  }

  private long copy(Uri source, File destination, long limit) throws IOException {
    try (InputStream input = getContentResolver().openInputStream(source);
        OutputStream output = new FileOutputStream(destination)) {
      if (input == null) throw new IOException("Cannot open selected file");
      byte[] buffer = new byte[256 * 1024];
      long total = 0;
      int count;
      while ((count = input.read(buffer)) != -1) {
        total += count;
        if (total > limit) throw new IOException("Selected files exceed the supported size");
        output.write(buffer, 0, count);
      }
      return total;
    }
  }

  private static void remove(File directory) {
    File[] files = directory.listFiles();
    if (files != null)
      for (File f : files)
        if (f.isDirectory()) remove(f);
        else f.delete();
    directory.delete();
  }
}
