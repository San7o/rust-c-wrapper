// SPDX-License-Identifier: MIT
// Author:  Giovanni Santini
// Mail:    giovanni.santini@proton.me
// Github:  @San7o

#include <stdio.h>
#include "libhello.h"

void hello_message(HelloStruct *cs, int a, char b)
{
  if (!cs)
    return;

  cs->x = a;
  cs->y = b;
  cs->message = "HELLO";
  
  printf("[C] Hello! I put some values in the struct\n");
}
