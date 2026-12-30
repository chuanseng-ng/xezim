/* Packed multi-dimensional selects through VPI — see vpi_packed_dims.sv. */
#include "vpi_user.h"
#include <stdio.h>
#include <string.h>

static int fails, bit_changes;

static vpiHandle get(const char *name) {
  return vpi_handle_by_name((PLI_BYTE8 *)name, NULL);
}

static vpiHandle idx(vpiHandle h, int i) {
  return h ? vpi_handle_by_index(h, i) : NULL;
}

/* Check a handle's full name, type, size, ranges and value. */
static void expect(vpiHandle h, const char *full, int type, int size, const char *ranges,
                   const char *bits) {
  if (!h) {
    vpi_printf("VPI FAIL %s: no handle\n", full);
    fails++;
    return;
  }
  char rs[128] = "";
  size_t n = 0;
  vpiHandle it = vpi_iterate(vpiRange, h), r;
  while (it && (r = vpi_scan(it))) {
    s_vpi_value lv = {.format = vpiIntVal}, rv = {.format = vpiIntVal};
    vpi_get_value(vpi_handle(vpiLeftRange, r), &lv);
    vpi_get_value(vpi_handle(vpiRightRange, r), &rv);
    n += snprintf(rs + n, sizeof rs - n, "[%d:%d]", (int)lv.value.integer, (int)rv.value.integer);
  }
  s_vpi_value v = {.format = vpiBinStrVal};
  vpi_get_value(h, &v);
  const char *got_full = vpi_get_str(vpiFullName, h);
  if (strcmp(got_full, full) || vpi_get(vpiType, h) != type || vpi_get(vpiSize, h) != size ||
      strcmp(rs, ranges) || strcmp(v.value.str, bits)) {
    vpi_printf("VPI FAIL %s: type=%d size=%d ranges=%s val=%s; expected %s type=%d size=%d "
               "ranges=%s val=%s\n",
               got_full, (int)vpi_get(vpiType, h), (int)vpi_get(vpiSize, h), rs, v.value.str,
               full, type, size, ranges, bits);
    fails++;
  }
}

static PLI_INT32 bit_changed(p_cb_data cb) {
  if (cb->value->value.scalar == vpi1) bit_changes++;
  return 0;
}

static PLI_INT32 at_two(p_cb_data cb) {
  (void)cb;
  vpiHandle p2 = get("top.p2"), p3 = get("top.p3"), pm = get("top.pm");
  vpiHandle pe = get("top.pe"), ps = get("top.ps"), um = get("top.um");
  /* vpiLogicVar 48, vpiRegBit 49, vpiEnumVar 617, vpiStructVar 618,
   * vpiPackedArrayVar 623. p2[0][3] was set at time 1; this runs at time 2. */
  expect(idx(p2, 1), "top.p2[1]", 48, 4, "[3:0]", "0001");
  expect(idx(idx(p2, 1), 2), "top.p2[1][2]", 49, 1, "", "0");
  expect(idx(p3, 1), "top.p3[1]", 48, 12, "[2:0][3:0]", "101010111100");
  expect(idx(idx(p3, 1), 2), "top.p3[1][2]", 48, 4, "[3:0]", "1010");
  expect(idx(idx(idx(p3, 1), 2), 0), "top.p3[1][2][0]", 49, 1, "", "0");
  expect(idx(pm, 5), "top.pm[5]", 48, 9, "[0:2][1:-1]", "101010010");
  expect(idx(idx(pm, 5), 0), "top.pm[5][0]", 48, 3, "[1:-1]", "101");
  expect(idx(idx(idx(pm, 4), 2), -1), "top.pm[4][2][-1]", 49, 1, "", "1");
  expect(idx(pe, 1), "top.pe[1]", 623, 8, "[3:0]", "00011011");
  expect(idx(idx(pe, 1), 3), "top.pe[1][3]", 617, 2, "", "00");
  expect(idx(ps, 1), "top.ps[1]", 618, 5, "", "10101");
  expect(idx(idx(ps, 1), 0), "top.ps[1][0]", 49, 1, "", "1");
  expect(idx(idx(um, 1), 0), "top.um[1][0]", 48, 4, "[3:0]", "0100");
  if (idx(p2, 8) || idx(idx(p2, 1), 4) || idx(idx(idx(p2, 1), 2), 0)) {
    vpi_printf("VPI FAIL an out-of-range or bit index returned a handle\n");
    fails++;
  }

  /* Writes through sub-handles reach the vector. */
  s_vpi_time t = {.type = vpiSimTime};
  s_vpi_value w = {.format = vpiIntVal, .value.integer = 0xD};
  vpi_put_value(idx(p2, 1), &w, &t, vpiNoDelay);
  s_vpi_value z = {.format = vpiIntVal, .value.integer = 0};
  vpi_put_value(idx(idx(idx(p3, 0), 1), 3), &z, &t, vpiNoDelay);
  vpi_printf("RESULT: %s\n", fails || bit_changes != 1 ? "FAILED" : "PASSED");
  if (bit_changes != 1) vpi_printf("VPI FAIL bit callback saw 1 %d times, expected once\n", bit_changes);
  return 0;
}

static PLI_INT32 at_start(p_cb_data cb) {
  (void)cb;
  /* A value-change callback on one packed bit: p2[0][3] becomes 1 at time 1. */
  s_vpi_time st = {.type = vpiSuppressTime};
  s_vpi_value sv = {.format = vpiScalarVal};
  s_cb_data v = {.reason = cbValueChange, .cb_rtn = bit_changed,
                 .obj = idx(idx(get("top.p2"), 0), 3), .time = &st, .value = &sv};
  vpi_register_cb(&v);
  s_vpi_time t = {.type = vpiSimTime, .low = 2};
  s_cb_data c = {.reason = cbAfterDelay, .cb_rtn = at_two, .time = &t};
  vpi_register_cb(&c);
  return 0;
}

static void startup(void) {
  s_cb_data cb = {.reason = cbStartOfSimulation, .cb_rtn = at_start};
  vpi_register_cb(&cb);
}

void (*vlog_startup_routines[])(void) = {startup, 0};
