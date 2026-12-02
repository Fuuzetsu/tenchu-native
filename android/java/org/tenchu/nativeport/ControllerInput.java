package org.tenchu.nativeport;

import android.content.Context;
import android.hardware.input.InputManager;
import android.os.Handler;
import android.os.Looper;
import android.view.InputDevice;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

final class ControllerInput implements InputManager.InputDeviceListener {
  private final InputManager manager;

  private static native void device(int id, String description);

  static native void focus(boolean focused);

  ControllerInput(Context context) {
    manager = context.getSystemService(InputManager.class);
    manager.registerInputDeviceListener(this, new Handler(Looper.getMainLooper()));
    for (int id : manager.getInputDeviceIds()) onInputDeviceAdded(id);
  }

  void close() {
    manager.unregisterInputDeviceListener(this);
    focus(false);
  }

  @Override
  public void onInputDeviceAdded(int id) {
    InputDevice input = manager.getInputDevice(id);
    if (input == null
        || !(input.supportsSource(InputDevice.SOURCE_GAMEPAD)
            || input.supportsSource(InputDevice.SOURCE_JOYSTICK))) return;
    try {
      JSONArray ranges = new JSONArray();
      for (InputDevice.MotionRange range : input.getMotionRanges()) {
        if ((range.getSource() & InputDevice.SOURCE_JOYSTICK) != InputDevice.SOURCE_JOYSTICK)
          continue;
        ranges.put(
            new JSONObject()
                .put("axis", range.getAxis())
                .put("min", range.getMin())
                .put("max", range.getMax())
                .put("flat", range.getFlat()));
      }
      device(
          id,
          new JSONObject()
              .put("name", input.getName())
              .put("vendor_id", input.getVendorId())
              .put("product_id", input.getProductId())
              .put("sources", input.getSources())
              .put("ranges", ranges)
              .toString());
    } catch (JSONException error) {
      android.util.Log.e("Tenchu", "Controller description", error);
    }
  }

  @Override
  public void onInputDeviceChanged(int id) {
    onInputDeviceRemoved(id);
    onInputDeviceAdded(id);
  }

  @Override
  public void onInputDeviceRemoved(int id) {
    device(id, "");
  }
}
