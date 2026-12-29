/* x/z written by vpi_put_value into 2-state objects — see vpi_two_state_put.sv. */
#include "vpi_user.h"
#include <string.h>

static int fails;

static vpiHandle get(const char *name) {
  return vpi_handle_by_name((PLI_BYTE8 *)name, NULL);
}

static void expect(const char *name, const char *want) {
  s_vpi_value r = {.format = vpiBinStrVal};
  vpi_get_value(get(name), &r);
  if (strcmp(r.value.str, want) != 0) {
    vpi_printf("VPI FAIL %s=%s, expected %s\n", name, r.value.str, want);
    fails++;
  }
}

static void put_vector_xz(vpiHandle h, int flags, PLI_UINT32 delay) {
  /* Bits [1:0] = x z: aval 10, bval 11. */
  s_vpi_vecval vv[2] = {{.aval = 0x2, .bval = 0x3}, {0, 0}};
  s_vpi_value v = {.format = vpiVectorVal, .value.vector = vv};
  s_vpi_time t = {.type = vpiSimTime, .low = delay};
  vpi_put_value(h, &v, &t, flags);
}

static void put_string(vpiHandle h, const char *bits, int flags) {
  s_vpi_value v = {.format = vpiBinStrVal, .value.str = (PLI_BYTE8 *)bits};
  s_vpi_time t = {.type = vpiSimTime};
  vpi_put_value(h, &v, &t, flags);
}

static PLI_INT32 at_two(p_cb_data cb) {
  (void)cb;
  expect("top.v_bits", "00");
  expect("top.s_int", "00000000000000000000000000000000");
  expect("top.sel_bits", "1101");
  expect("top.f_byte", "00000000");
  expect("top.i_byte", "00000000");
  expect("top.t_short", "0000000000000000");
  expect("top.v_logic", "xz");
  vpi_printf("RESULT: %s\n", fails ? "FAILED" : "PASSED");
  return 0;
}

static PLI_INT32 at_start(p_cb_data cb) {
  (void)cb;
  /* Immediate writes read back at once. */
  put_vector_xz(get("top.v_bits"), vpiNoDelay, 0);
  expect("top.v_bits", "00");
  put_string(get("top.s_int"), "xzxz", vpiNoDelay);
  expect("top.s_int", "00000000000000000000000000000000");
  s_vpi_value sc = {.format = vpiScalarVal, .value.scalar = vpiX};
  s_vpi_time t0 = {.type = vpiSimTime};
  vpi_put_value(vpi_handle_by_index(get("top.sel_bits"), 1), &sc, &t0, vpiNoDelay);
  expect("top.sel_bits", "1101");
  put_string(get("top.f_byte"), "zzzzxxxx", vpiForceFlag);
  expect("top.f_byte", "00000000");
  put_vector_xz(get("top.v_logic"), vpiNoDelay, 0);
  expect("top.v_logic", "xz");
  /* Scheduled writes land later in time step 0 or at time 1;
   * they are checked at time 2. */
  put_vector_xz(get("top.i_byte"), vpiInertialDelay, 0);
  put_vector_xz(get("top.t_short"), vpiTransportDelay, 1);

  s_vpi_time t = {.type = vpiSimTime, .low = 2};
  s_cb_data c = {.reason = cbAfterDelay, .cb_rtn = at_two, .time = &t};
  vpi_register_cb(&c);
  return 0;
}

static void startup(void) {
  s_vpi_time t = {.type = vpiSimTime};
  s_cb_data cb = {.reason = cbStartOfSimulation, .cb_rtn = at_start, .time = &t};
  vpi_register_cb(&cb);
}

void (*vlog_startup_routines[])(void) = {startup, 0};
