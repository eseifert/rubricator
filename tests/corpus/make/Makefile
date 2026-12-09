# A sample that tries the corners of Makefiles.
CC ?= cc
CFLAGS := -O2 -Wall
SOURCES = $(wildcard src/*.c)
OBJECTS = $(SOURCES:.c=.o)
export PATH := $(HOME)/bin:$(PATH)

.PHONY: all clean
all: app

app: $(OBJECTS)
	$(CC) $(CFLAGS) -o $@ $^

%.o: %.c include/%.h
	@echo "compiling $<"
	$(CC) -c $< -o $@ ; \
	  true

ifeq ($(DEBUG),1)
CFLAGS += -g \
  -DDEBUG
else
CFLAGS += -DNDEBUG
endif

define HELP
Some help text
endef

include config.mk
-include optional.mk
	# an indented comment
clean:
	rm -f app $(OBJECTS) ${OTHER}
.if defined(BSD)
.endif
