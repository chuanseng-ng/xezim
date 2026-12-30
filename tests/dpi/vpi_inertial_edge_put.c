/* A zero-delay inertial put from a clock edge callback — see vpi_inertial_edge_put.sv. */
#include "vpi_user.h"

static int fails, edges, level, checks;

static vpiHandle get(const char *name) {
  return vpi_handle_by_name((PLI_BYTE8 *)name, NULL);
}

static int read_int(const char *name) {
  s_vpi_value v = {.format = vpiIntVal};
  vpi_get_value(get(name), &v);
  return v.value.integer;
}

static void put_int(const char *name, int x, int flags) {
  s_vpi_value v = {.format = vpiIntVal, .value.integer = x};
  s_vpi_time t = {.type = vpiSimTime};
  vpi_put_value(get(name), &v, &t, flags);
}

static void expect(const char *name, int want, int time) {
  int got = read_int(name);
  if (got != want) {
    vpi_printf("VPI FAIL t=%d %s=%d, expected %d\n", time, name, got, want);
    fails++;
  }
}

/* ReadOnly after edge n: the flops have taken this edge's samples. */
static PLI_INT32 read_only(p_cb_data cb) {
  int t = (int)cb->time->low;
  int n = (int)(long)cb->user_data;
  if (n == 2) {
    expect("top.q", 0, t);  /* sampled the old d */
    expect("top.q2", 1, t); /* the vpiNoDelay write was visible */
  } else if (n == 3) {
    expect("top.q", 1, t);
    checks++;
  }
  if (n >= 3) {
    vpi_printf("RESULT: %s\n", fails || !checks ? "FAILED" : "PASSED");
  }
  return 0;
}

static PLI_INT32 clk_change(p_cb_data cb) {
  (void)cb;
  if (read_int("top.clk") != 1) return 0;
  edges++;
  if (edges == 2) {
    put_int("top.d", 1, vpiInertialDelay);
    /* Not visible in the delta of the write. */
    expect("top.d", 0, 15);
    put_int("top.d2", 1, vpiNoDelay);
  }
  if (edges == 2 || edges == 3) {
    s_vpi_time t = {.type = vpiSimTime};
    s_cb_data c = {.reason = cbReadOnlySynch, .cb_rtn = read_only, .time = &t,
                   .user_data = (PLI_BYTE8 *)(long)edges};
    vpi_register_cb(&c);
  }
  return 0;
}

static PLI_INT32 toggle(p_cb_data cb);

static void after(int dt) {
  s_vpi_time t = {.type = vpiSimTime, .low = dt};
  s_cb_data c = {.reason = cbAfterDelay, .cb_rtn = toggle, .time = &t};
  vpi_register_cb(&c);
}

static PLI_INT32 toggle(p_cb_data cb) {
  (void)cb;
  level ^= 1;
  put_int("top.clk", level, vpiInertialDelay);
  after(5);
  return 0;
}

static PLI_INT32 at_start(p_cb_data cb) {
  (void)cb;
  s_vpi_time st = {.type = vpiSuppressTime};
  s_vpi_value sv = {.format = vpiSuppressVal};
  s_cb_data v = {.reason = cbValueChange, .cb_rtn = clk_change, .obj = get("top.clk"),
                 .time = &st, .value = &sv};
  vpi_register_cb(&v);
  after(5);
  return 0;
}

static void startup(void) {
  s_cb_data cb = {.reason = cbStartOfSimulation, .cb_rtn = at_start};
  vpi_register_cb(&cb);
}

void (*vlog_startup_routines[])(void) = {startup, 0};
