/* Escaped identifiers through VPI — see vpi_escaped_names.sv. */
#include "vpi_user.h"
#include <string.h>

static int fails;

static void check_str(const char *what, const char *got, const char *want) {
  if (!got || strcmp(got, want) != 0) {
    vpi_printf("VPI FAIL %s=[%s], expected [%s]\n", what, got ? got : "(null)", want);
    fails++;
  }
}

/* Look `name` up and check the handle's vpiName and vpiFullName. */
static vpiHandle lookup(const char *name, vpiHandle scope, const char *want_name,
                        const char *want_full) {
  vpiHandle h = vpi_handle_by_name((PLI_BYTE8 *)name, scope);
  if (!h) {
    vpi_printf("VPI FAIL lookup [%s] returned NULL\n", name);
    fails++;
    return NULL;
  }
  check_str("vpiName", vpi_get_str(vpiName, h), want_name);
  check_str("vpiFullName", vpi_get_str(vpiFullName, h), want_full);
  return h;
}

static PLI_INT32 at_start(p_cb_data cb) {
  (void)cb;
  vpiHandle top = vpi_handle_by_name("top", NULL);

  /* Iteration reports the escaped spelling. */
  int seen = 0;
  vpiHandle it = vpi_iterate(vpiReg, top), h;
  while (it && (h = vpi_scan(it))) {
    const char *n = vpi_get_str(vpiName, h);
    if (strcmp(n, "\\weird.signal[1] ") == 0) {
      check_str("iterated vpiFullName", vpi_get_str(vpiFullName, h), "top.\\weird.signal[1] ");
      seen |= 1;
    } else if (strcmp(n, "bus$x") == 0) {
      seen |= 2;
    }
  }
  if (seen != 3) {
    vpi_printf("VPI FAIL iteration found mask %d, expected 3\n", seen);
    fails++;
  }

  vpiHandle w = lookup("top.\\weird.signal[1] ", NULL, "\\weird.signal[1] ",
                       "top.\\weird.signal[1] ");
  lookup("\\weird.signal[1] ", top, "\\weird.signal[1] ", "top.\\weird.signal[1] ");
  vpiHandle b = lookup("top.\\bus$x ", NULL, "bus$x", "top.bus$x");
  lookup("top.u.\\p.q ", NULL, "\\p.q ", "top.u.\\p.q ");
  lookup("top.u.\\in[0] ", NULL, "\\in[0] ", "top.u.\\in[0] ");
  vpiHandle p = lookup("top.u.\\w-idth ", NULL, "\\w-idth ", "top.u.\\w-idth ");
  if (p) {
    s_vpi_value pv = {.format = vpiIntVal};
    vpi_get_value(p, &pv);
    if (pv.value.integer != 3) {
      vpi_printf("VPI FAIL w-idth=%d, expected 3\n", (int)pv.value.integer);
      fails++;
    }
  }

  /* Values go through the escaped handles. */
  s_vpi_time t = {.type = vpiSimTime};
  if (w) {
    s_vpi_value v = {.format = vpiScalarVal, .value.scalar = vpi1};
    vpi_put_value(w, &v, &t, vpiNoDelay);
    s_vpi_value r = {.format = vpiBinStrVal};
    vpi_get_value(w, &r);
    check_str("weird.signal[1] value", r.value.str, "1");
  }
  if (b) {
    s_vpi_value v = {.format = vpiHexStrVal, .value.str = "9"};
    vpi_put_value(b, &v, &t, vpiNoDelay);
  }
  vpi_printf("RESULT: %s\n", fails ? "FAILED" : "PASSED");
  return 0;
}

static void startup(void) {
  s_cb_data cb = {.reason = cbStartOfSimulation, .cb_rtn = at_start};
  vpi_register_cb(&cb);
}

void (*vlog_startup_routines[])(void) = {startup, 0};
