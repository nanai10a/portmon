#!/bin/bash
#
# ephemeral-port-monitor.sh
# Real-time CLI dashboard for monitoring macOS ephemeral port exhaustion
#
# This tool helps diagnose "Can't assign requested address" errors
# caused by TIME_WAIT accumulation and ephemeral port exhaustion.
#

set -e

# ============================================================================
# Configuration
# ============================================================================

REFRESH_INTERVAL=2
USE_COLOR=true
RUN_ONCE=false
SHOW_HELP=false
SHOW_PROCESSES=false
PROCESSES_ONLY=false
SHOW_PROCESS_VIEW=false  # Toggle state for 'p' key

# ANSI Colors
if [[ "$USE_COLOR" == true ]]; then
    RED='\033[0;31m'
    GREEN='\033[0;32m'
    YELLOW='\033[0;33m'
    BLUE='\033[0;34m'
    CYAN='\033[0;36m'
    BOLD='\033[1m'
    DIM='\033[2m'
    NC='\033[0m' # No Color
else
    RED=''
    GREEN=''
    YELLOW=''
    BLUE=''
    CYAN=''
    BOLD=''
    DIM=''
    NC=''
fi

# Box drawing characters
BOX_TL='╔'
BOX_TR='╗'
BOX_BL='╚'
BOX_BR='╝'
BOX_H='═'
BOX_V='║'
BOX_VL='╠'
BOX_VR='╣'
BOX_HD='╦'
BOX_HU='╩'
BOX_CROSS='╬'

# ============================================================================
# Argument Parsing
# ============================================================================

show_help() {
    cat << EOF
Usage: $(basename "$0") [OPTIONS]

macOS Ephemeral Port Monitor - Real-time dashboard for port exhaustion analysis

Options:
  -i, --interval SECONDS    Refresh interval (default: 2)
  -n, --no-color           Disable color output
  -1, --once               Run once and exit (no dashboard mode)
  -p, --processes          Include process analysis section
  -P, --processes-only     Show only process analysis (implies -p)
  -h, --help               Show this help message

Examples:
  $(basename "$0")              # Run with defaults (2 second refresh)
  $(basename "$0") -i 5         # Refresh every 5 seconds
  $(basename "$0") -1           # One-shot mode, print and exit
  $(basename "$0") -p           # Include process connection analysis
  $(basename "$0") -P           # Show only process analysis
  $(basename "$0") -n           # No colors (for piping/logging)

Metrics Explained:
  PORT RANGE       Ephemeral port range available for outgoing connections
  pcbcount         Total TCP Protocol Control Blocks in kernel
  TIME_WAIT        Connections waiting to ensure remote received final ACK
  ESTABLISHED      Active connections
  Utilization      (TIME_WAIT + other) / available ports

Process Analysis (with -p):
  Shows which processes own TCP connections (via lsof)
  Note: TIME_WAIT sockets are usually orphaned (kernel-only, not visible)
  Run with sudo for complete visibility across all processes

Interactive Keys:
  q                Quit
  r                Refresh immediately
  p                Toggle process analysis view

Status Indicators:
  GREEN            Utilization < 50% - Healthy
  YELLOW           Utilization 50-80% - Warning
  RED              Utilization > 80% - Critical, port exhaustion imminent

EOF
    exit 0
}

parse_args() {
    while [[ $# -gt 0 ]]; do
        case $1 in
            -i|--interval)
                REFRESH_INTERVAL="$2"
                shift 2
                ;;
            -n|--no-color)
                USE_COLOR=false
                RED='' GREEN='' YELLOW='' BLUE='' CYAN='' BOLD='' DIM='' NC=''
                shift
                ;;
            -1|--once)
                RUN_ONCE=true
                shift
                ;;
            -p|--processes)
                SHOW_PROCESSES=true
                SHOW_PROCESS_VIEW=true
                shift
                ;;
            -P|--processes-only)
                SHOW_PROCESSES=true
                PROCESSES_ONLY=true
                SHOW_PROCESS_VIEW=true
                shift
                ;;
            -h|--help)
                show_help
                ;;
            *)
                echo "Unknown option: $1"
                echo "Use -h or --help for usage information"
                exit 1
                ;;
        esac
    done
}

# ============================================================================
# Terminal Setup and Cleanup
# ============================================================================

# Save terminal state
TERM_SAVED=false

setup_terminal() {
    if [[ "$RUN_ONCE" == true ]]; then
        return
    fi
    # Save cursor position and switch to alternate screen buffer
    printf '\033[?1049h'  # Switch to alternate screen
    printf '\033[?25l'    # Hide cursor
    TERM_SAVED=true
}

cleanup_terminal() {
    if [[ "$TERM_SAVED" == true ]]; then
        printf '\033[?25h'    # Show cursor
        printf '\033[?1049l'  # Switch back to main screen
    fi
}

# Trap for clean exit
trap cleanup_terminal EXIT INT TERM

# ============================================================================
# Data Collection Functions
# ============================================================================

# Get ephemeral port range
get_port_range() {
    PORT_FIRST=$(sysctl -n net.inet.ip.portrange.first 2>/dev/null || echo "49152")
    PORT_LAST=$(sysctl -n net.inet.ip.portrange.last 2>/dev/null || echo "65535")
    PORT_HIFIRST=$(sysctl -n net.inet.ip.portrange.hifirst 2>/dev/null || echo "$PORT_FIRST")
    PORT_AVAILABLE=$((PORT_LAST - PORT_FIRST + 1))
}

# Get TCP PCB count
get_tcp_pcbcount() {
    TCP_PCBCOUNT=$(sysctl -n net.inet.tcp.pcbcount 2>/dev/null || echo "0")
}

# Get MSL (Maximum Segment Lifetime)
get_msl() {
    TCP_MSL=$(sysctl -n net.inet.tcp.msl 2>/dev/null || echo "15000")
}

# Get TCP state counts from netstat
get_tcp_states() {
    local netstat_output
    netstat_output=$(netstat -anp tcp 2>/dev/null || true)

    # Use awk to count all states in a single pass
    eval "$(echo "$netstat_output" | awk '
        /TIME_WAIT/     { tw++ }
        /ESTABLISHED/   { est++ }
        /CLOSE_WAIT/    { cw++ }
        /FIN_WAIT_1/    { fw1++ }
        /FIN_WAIT_2/    { fw2++ }
        /LISTEN/        { listen++ }
        /SYN_SENT/      { ss++ }
        /SYN_RECEIVED/  { sr++ }
        /LAST_ACK/      { la++ }
        /CLOSING/       { closing++ }
        END {
            printf "STATE_TIME_WAIT=%d\n", tw+0
            printf "STATE_ESTABLISHED=%d\n", est+0
            printf "STATE_CLOSE_WAIT=%d\n", cw+0
            printf "STATE_FIN_WAIT_1=%d\n", fw1+0
            printf "STATE_FIN_WAIT_2=%d\n", fw2+0
            printf "STATE_LISTEN=%d\n", listen+0
            printf "STATE_SYN_SENT=%d\n", ss+0
            printf "STATE_SYN_RECEIVED=%d\n", sr+0
            printf "STATE_LAST_ACK=%d\n", la+0
            printf "STATE_CLOSING=%d\n", closing+0
        }
    ')"

    # Calculate total (excluding LISTEN as those don't consume ephemeral ports)
    STATE_TOTAL=$((STATE_TIME_WAIT + STATE_ESTABLISHED + STATE_CLOSE_WAIT +
                   STATE_FIN_WAIT_1 + STATE_FIN_WAIT_2 + STATE_SYN_SENT +
                   STATE_SYN_RECEIVED + STATE_LAST_ACK + STATE_CLOSING))
}

# Get top TIME_WAIT destinations
get_top_timewait() {
    TOP_TIMEWAIT=$(netstat -anp tcp 2>/dev/null | \
        awk '/TIME_WAIT/ {
            # Extract foreign address (5th column)
            split($5, parts, ".")
            if (length(parts) >= 4) {
                ip = parts[1]"."parts[2]"."parts[3]"."parts[4]
                count[ip]++
            }
        }
        END {
            for (ip in count) {
                printf "%d|%s\n", count[ip], ip
            }
        }' | sort -t'|' -k1 -nr | head -5)
}

# ============================================================================
# Process Analysis Functions
# ============================================================================

# Check if running with sudo
is_root() {
    [[ $EUID -eq 0 ]]
}

# Get process connections via lsof
# Populates PROCESS_DATA with format: count|command|pid|established|close_wait|fin_wait|listen|other
get_process_connections() {
    local lsof_output

    # Run lsof - works better with sudo but still useful without
    lsof_output=$(lsof -nP -iTCP 2>/dev/null || true)

    # Count total lsof visible sockets
    LSOF_VISIBLE_COUNT=$(echo "$lsof_output" | awk 'NR>1 {count++} END {print count+0}')

    # Parse lsof output and aggregate by COMMAND:PID with state breakdown
    # Note: Using BSD awk compatible syntax (no GNU awk extensions)
    PROCESS_DATA=$(echo "$lsof_output" | awk '
        NR > 1 {
            cmd = $1
            pid = $2
            # The last column contains state info like (ESTABLISHED) or *:port (LISTEN)
            line = $0

            # Extract state from the line
            state = "OTHER"
            if (line ~ /\(ESTABLISHED\)/) {
                state = "ESTABLISHED"
            } else if (line ~ /\(CLOSE_WAIT\)/) {
                state = "CLOSE_WAIT"
            } else if (line ~ /\(FIN_WAIT/) {
                state = "FIN_WAIT"
            } else if (line ~ /\(LISTEN\)/) {
                state = "LISTEN"
            } else if (line ~ /\(TIME_WAIT\)/) {
                state = "TIME_WAIT"
            } else if (line ~ /\(SYN_SENT\)/) {
                state = "SYN_SENT"
            }

            key = cmd "|" pid
            total[key]++

            if (state == "ESTABLISHED") {
                established[key]++
            } else if (state == "CLOSE_WAIT") {
                close_wait[key]++
            } else if (state == "FIN_WAIT") {
                fin_wait[key]++
            } else if (state == "LISTEN") {
                listen[key]++
            } else if (state == "TIME_WAIT") {
                time_wait[key]++
            } else {
                other[key]++
            }
        }
        END {
            for (key in total) {
                split(key, parts, "|")
                cmd = parts[1]
                pid = parts[2]
                printf "%d|%s|%s|%d|%d|%d|%d|%d|%d\n", \
                    total[key], cmd, pid, \
                    established[key]+0, close_wait[key]+0, fin_wait[key]+0, \
                    listen[key]+0, time_wait[key]+0, other[key]+0
            }
        }
    ' | sort -t'|' -k1 -nr | head -10)

    # Calculate orphaned sockets (netstat total - lsof visible)
    local netstat_total
    netstat_total=$(netstat -anp tcp 2>/dev/null | awk 'NR>2 {count++} END {print count+0}')
    NETSTAT_TOTAL_COUNT=$netstat_total
    ORPHANED_COUNT=$((netstat_total - LSOF_VISIBLE_COUNT))
    if [[ $ORPHANED_COUNT -lt 0 ]]; then
        ORPHANED_COUNT=0
    fi

    # Calculate orphan percentage
    if [[ $NETSTAT_TOTAL_COUNT -gt 0 ]]; then
        ORPHAN_PERCENT=$((ORPHANED_COUNT * 100 / NETSTAT_TOTAL_COUNT))
    else
        ORPHAN_PERCENT=0
    fi

    # Detect warnings
    PROCESS_WARNINGS=""

    # Check for CLOSE_WAIT accumulation (indicates app not closing sockets)
    echo "$PROCESS_DATA" | while IFS='|' read -r total cmd pid est cw fw listen tw other; do
        if [[ $cw -gt 5 ]]; then
            PROCESS_WARNINGS="${PROCESS_WARNINGS}${cmd} (PID ${pid}): ${cw} CLOSE_WAIT sockets - possible connection leak\n"
        fi
    done

    # Check for high orphan rate
    if [[ $ORPHAN_PERCENT -gt 90 ]]; then
        PROCESS_WARNINGS="${PROCESS_WARNINGS}High orphan rate (${ORPHAN_PERCENT}%) indicates rapid short-lived connection pattern\n"
    fi
}

# Collect all metrics
collect_metrics() {
    get_port_range
    get_tcp_pcbcount
    get_msl
    get_tcp_states
    get_top_timewait

    # Collect process data if needed
    if [[ "$SHOW_PROCESS_VIEW" == true ]]; then
        get_process_connections
    fi

    # Calculate utilization percentage
    if [[ $PORT_AVAILABLE -gt 0 ]]; then
        UTILIZATION=$((STATE_TOTAL * 100 / PORT_AVAILABLE))
    else
        UTILIZATION=0
    fi

    # Calculate TIME_WAIT percentage
    if [[ $PORT_AVAILABLE -gt 0 ]]; then
        TW_PERCENT=$((STATE_TIME_WAIT * 100 / PORT_AVAILABLE))
    else
        TW_PERCENT=0
    fi
}

# ============================================================================
# Display Functions
# ============================================================================

# Get terminal dimensions
get_terminal_size() {
    TERM_COLS=$(tput cols 2>/dev/null || echo 80)
    TERM_ROWS=$(tput lines 2>/dev/null || echo 24)
}

# Draw a horizontal line
draw_hline() {
    local width=$1
    local left_char=$2
    local right_char=$3
    local fill_char=${4:-$BOX_H}

    printf "%s" "$left_char"
    for ((i = 1; i < width - 1; i++)); do
        printf "%s" "$fill_char"
    done
    printf "%s\n" "$right_char"
}

# Draw a progress bar
draw_progress_bar() {
    local percent=$1
    local width=${2:-20}
    local filled=$((percent * width / 100))
    local empty=$((width - filled))

    # Choose color based on percentage
    local color
    if [[ $percent -lt 50 ]]; then
        color=$GREEN
    elif [[ $percent -lt 80 ]]; then
        color=$YELLOW
    else
        color=$RED
    fi

    printf "${color}"
    for ((i = 0; i < filled; i++)); do
        printf "█"
    done
    printf "${DIM}"
    for ((i = 0; i < empty; i++)); do
        printf "░"
    done
    printf "${NC}"
}

# Get status label based on utilization
get_status_label() {
    local percent=$1
    if [[ $percent -lt 50 ]]; then
        printf "${GREEN}${BOLD}[HEALTHY]${NC}"
    elif [[ $percent -lt 80 ]]; then
        printf "${YELLOW}${BOLD}[WARNING]${NC}"
    else
        printf "${RED}${BOLD}[CRITICAL]${NC}"
    fi
}

# Format number with padding
pad_number() {
    printf "%${2}d" "$1"
}

# Move cursor to position
move_cursor() {
    printf '\033[%d;%dH' "$1" "$2"
}

# Clear screen
clear_screen() {
    printf '\033[2J'
    move_cursor 1 1
}

# ============================================================================
# Process Analysis Renderer
# ============================================================================

render_process_analysis() {
    local width=80

    # Section header
    draw_hline $width "$BOX_VL" "$BOX_VR"
    local sudo_indicator=""
    if is_root; then
        sudo_indicator="${GREEN}(sudo)${NC}"
    else
        sudo_indicator="${YELLOW}(user only)${NC}"
    fi
    printf "${BOX_V}  ${BOLD}PROCESS CONNECTION ANALYSIS${NC}  $sudo_indicator                                ${BOX_V}\n"
    draw_hline $width "$BOX_VL" "$BOX_VR"

    # Header row
    printf "${BOX_V}  ${DIM}%-15s %6s %6s %6s %6s %6s %6s %6s${NC}  ${BOX_V}\n" \
        "PROCESS" "PID" "ESTAB" "CL_W" "FIN_W" "LISTN" "TW" "TOTAL"
    printf "${BOX_V}  ${DIM}─────────────────────────────────────────────────────────────────────────${NC}  ${BOX_V}\n"

    # Process rows
    local rank=1
    if [[ -n "$PROCESS_DATA" ]]; then
        while IFS='|' read -r total cmd pid est cw fw listen tw other; do
            if [[ -n "$total" && -n "$cmd" ]]; then
                # Truncate command name if too long
                local short_cmd="${cmd:0:14}"

                # Color code based on concerning states
                local cw_color="${NC}"
                if [[ $cw -gt 5 ]]; then
                    cw_color="${RED}"
                elif [[ $cw -gt 0 ]]; then
                    cw_color="${YELLOW}"
                fi

                printf "${BOX_V}  %-15s %6s ${GREEN}%6d${NC} ${cw_color}%6d${NC} %6d %6d %6d ${CYAN}%6d${NC}  ${BOX_V}\n" \
                    "$short_cmd" "$pid" "$est" "$cw" "$fw" "$listen" "$tw" "$total"
                ((rank++))
            fi
        done <<< "$PROCESS_DATA"
    fi

    # Fill remaining rows if less than 5
    while [[ $rank -le 5 ]]; do
        printf "${BOX_V}  ${DIM}%-15s %6s %6s %6s %6s %6s %6s %6s${NC}  ${BOX_V}\n" \
            "-" "-" "-" "-" "-" "-" "-" "-"
        ((rank++))
    done

    # Socket ownership summary
    draw_hline $width "$BOX_VL" "$BOX_VR"
    printf "${BOX_V}  ${BOLD}SOCKET OWNERSHIP SUMMARY${NC}                                                  ${BOX_V}\n"
    printf "${BOX_V}  ${DIM}─────────────────────────────────────────────────────────────────────────${NC}  ${BOX_V}\n"

    local lsof_percent=0
    if [[ $NETSTAT_TOTAL_COUNT -gt 0 ]]; then
        lsof_percent=$((LSOF_VISIBLE_COUNT * 100 / NETSTAT_TOTAL_COUNT))
    fi

    printf "${BOX_V}  Total TCP sockets (netstat):  ${CYAN}%8d${NC}                                    ${BOX_V}\n" "$NETSTAT_TOTAL_COUNT"
    printf "${BOX_V}  Process-owned (lsof visible): ${GREEN}%8d${NC}  (%3d%%)                              ${BOX_V}\n" "$LSOF_VISIBLE_COUNT" "$lsof_percent"
    printf "${BOX_V}  Orphaned (kernel TIME_WAIT):  ${YELLOW}%8d${NC}  (%3d%%)                              ${BOX_V}\n" "$ORPHANED_COUNT" "$ORPHAN_PERCENT"

    # Warnings section if any
    if [[ $STATE_CLOSE_WAIT -gt 5 ]] || [[ $ORPHAN_PERCENT -gt 90 ]]; then
        draw_hline $width "$BOX_VL" "$BOX_VR"
        printf "${BOX_V}  ${BOLD}${YELLOW}WARNINGS${NC}                                                                  ${BOX_V}\n"
        printf "${BOX_V}  ${DIM}─────────────────────────────────────────────────────────────────────────${NC}  ${BOX_V}\n"

        # Check for CLOSE_WAIT issues in process data
        if [[ -n "$PROCESS_DATA" ]]; then
            while IFS='|' read -r total cmd pid est cw fw listen tw other; do
                if [[ $cw -gt 5 ]]; then
                    printf "${BOX_V}  ${YELLOW}!${NC} ${cmd} (PID ${pid}): ${RED}${cw}${NC} CLOSE_WAIT - possible leak           ${BOX_V}\n"
                fi
            done <<< "$PROCESS_DATA"
        fi

        if [[ $ORPHAN_PERCENT -gt 90 ]]; then
            printf "${BOX_V}  ${YELLOW}!${NC} High orphan rate indicates rapid short-lived connections             ${BOX_V}\n"
        fi
    fi
}

# ============================================================================
# Dashboard Renderer
# ============================================================================

render_dashboard() {
    local width=80
    local timestamp
    timestamp=$(date '+%Y-%m-%d %H:%M:%S')

    if [[ "$RUN_ONCE" != true ]]; then
        clear_screen
    fi

    # For processes-only mode, just render process analysis
    if [[ "$PROCESSES_ONLY" == true ]]; then
        # Title for processes-only mode
        draw_hline $width "$BOX_TL" "$BOX_TR"
        printf "${BOX_V}${BOLD}${CYAN}%*s${NC}${BOX_V}\n" $(((width - 2 + 34) / 2)) "macOS Ephemeral Port Monitor"
        printf "${BOX_V}${DIM}%*s${NC}${BOX_V}\n" $(((width - 2 + ${#timestamp}) / 2)) "$timestamp"
        render_process_analysis
        # Footer
        draw_hline $width "$BOX_VL" "$BOX_VR"
        printf "${BOX_V}  MSL: ${CYAN}%dms${NC}" "$TCP_MSL"
        if [[ "$RUN_ONCE" != true ]]; then
            printf "  ${DIM}│${NC}  Refresh: ${CYAN}%ds${NC}  ${DIM}│${NC}  ${DIM}q:${NC} quit  ${DIM}│${NC}  ${DIM}r:${NC} refresh  ${DIM}│${NC}  ${DIM}p:${NC} ports     ${BOX_V}\n" "$REFRESH_INTERVAL"
        else
            printf "  ${DIM}│${NC}  TIME_WAIT duration: ~${CYAN}%dms${NC}                                  ${BOX_V}\n" "$((TCP_MSL * 2))"
        fi
        draw_hline $width "$BOX_BL" "$BOX_BR"
        return
    fi

    # Title
    draw_hline $width "$BOX_TL" "$BOX_TR"
    printf "${BOX_V}${BOLD}${CYAN}%*s${NC}${BOX_V}\n" $(((width - 2 + 34) / 2)) "macOS Ephemeral Port Monitor"
    printf "${BOX_V}${DIM}%*s${NC}${BOX_V}\n" $(((width - 2 + ${#timestamp}) / 2)) "$timestamp"
    draw_hline $width "$BOX_VL" "$BOX_VR"

    # Port Range and TCP States side by side
    printf "${BOX_V}  ${BOLD}PORT RANGE${NC}              ${BOX_V}  ${BOLD}TCP STATES${NC}                                    ${BOX_V}\n"
    printf "${BOX_V}  First: ${CYAN}%-17d${NC}${BOX_V}  pcbcount:    ${CYAN}%-30d${NC}${BOX_V}\n" "$PORT_FIRST" "$TCP_PCBCOUNT"
    printf "${BOX_V}  Last:  ${CYAN}%-17d${NC}${BOX_V}  TIME_WAIT:   ${YELLOW}%-6d${NC}" "$PORT_LAST" "$STATE_TIME_WAIT"
    draw_progress_bar $TW_PERCENT 10
    printf " %3d%%               ${BOX_V}\n" "$TW_PERCENT"
    printf "${BOX_V}  Available: ${CYAN}%-13d${NC}${BOX_V}  ESTABLISHED: ${GREEN}%-30d${NC}${BOX_V}\n" "$PORT_AVAILABLE" "$STATE_ESTABLISHED"
    printf "${BOX_V}  HiFirst: ${CYAN}%-14d${NC}${BOX_V}  CLOSE_WAIT:  %-30d ${BOX_V}\n" "$PORT_HIFIRST" "$STATE_CLOSE_WAIT"
    printf "${BOX_V}                          ${BOX_V}  FIN_WAIT_1:  %-30d ${BOX_V}\n" "$STATE_FIN_WAIT_1"
    printf "${BOX_V}  ${BOLD}UTILIZATION${NC}             ${BOX_V}  FIN_WAIT_2:  %-30d ${BOX_V}\n" "$STATE_FIN_WAIT_2"
    printf "${BOX_V}  "
    draw_progress_bar $UTILIZATION 14
    printf " %3d%%     ${BOX_V}  LISTEN:      %-30d ${BOX_V}\n" "$UTILIZATION" "$STATE_LISTEN"
    printf "${BOX_V}  "
    get_status_label $UTILIZATION
    printf "                ${BOX_V}  SYN_SENT:    %-30d ${BOX_V}\n" "$STATE_SYN_SENT"

    # Top TIME_WAIT destinations section
    draw_hline $width "$BOX_VL" "$BOX_VR"
    printf "${BOX_V}  ${BOLD}TOP TIME_WAIT DESTINATIONS${NC}                                                 ${BOX_V}\n"

    local rank=1
    if [[ -n "$TOP_TIMEWAIT" ]]; then
        while IFS='|' read -r count ip; do
            if [[ -n "$count" && -n "$ip" ]]; then
                printf "${BOX_V}  ${DIM}%d.${NC} %-20s ${YELLOW}%6d${NC} connections                              ${BOX_V}\n" "$rank" "$ip" "$count"
                ((rank++))
            fi
        done <<< "$TOP_TIMEWAIT"
    fi

    # Fill remaining rows if less than 5
    while [[ $rank -le 5 ]]; do
        printf "${BOX_V}  ${DIM}%d.${NC} %-20s                                                  ${BOX_V}\n" "$rank" "-"
        ((rank++))
    done

    # Process analysis section if enabled
    if [[ "$SHOW_PROCESS_VIEW" == true ]]; then
        render_process_analysis
    fi

    # Footer with MSL and controls
    draw_hline $width "$BOX_VL" "$BOX_VR"
    printf "${BOX_V}  MSL: ${CYAN}%dms${NC}" "$TCP_MSL"
    if [[ "$RUN_ONCE" != true ]]; then
        local p_label="procs"
        if [[ "$SHOW_PROCESS_VIEW" == true ]]; then
            p_label="${CYAN}procs${NC}"
        fi
        printf "  ${DIM}│${NC}  Refresh: ${CYAN}%ds${NC}  ${DIM}│${NC}  ${DIM}q:${NC} quit  ${DIM}│${NC}  ${DIM}r:${NC} refresh  ${DIM}│${NC}  ${DIM}p:${NC} $p_label   ${BOX_V}\n" "$REFRESH_INTERVAL"
    else
        printf "  ${DIM}│${NC}  TIME_WAIT duration: ~${CYAN}%dms${NC}                                  ${BOX_V}\n" "$((TCP_MSL * 2))"
    fi
    draw_hline $width "$BOX_BL" "$BOX_BR"

    # Additional info when critical
    if [[ $UTILIZATION -ge 80 ]]; then
        echo ""
        printf "${RED}${BOLD}WARNING:${NC} Port exhaustion imminent!\n"
        printf "${DIM}Consider expanding port range:${NC}\n"
        printf "  sudo sysctl -w net.inet.ip.portrange.first=32768\n"
        printf "  sudo sysctl -w net.inet.ip.portrange.hifirst=32768\n"
    fi
}

# ============================================================================
# Main Loop
# ============================================================================

main() {
    parse_args "$@"

    # Check if running on macOS
    if [[ "$(uname)" != "Darwin" ]]; then
        echo "Error: This tool is designed for macOS only."
        exit 1
    fi

    setup_terminal

    if [[ "$RUN_ONCE" == true ]]; then
        collect_metrics
        render_dashboard
        exit 0
    fi

    # Main loop
    while true; do
        get_terminal_size
        collect_metrics
        render_dashboard

        # Wait for input or timeout
        if read -t "$REFRESH_INTERVAL" -n 1 key 2>/dev/null; then
            case $key in
                q|Q)
                    cleanup_terminal
                    exit 0
                    ;;
                r|R)
                    # Immediate refresh - continue to next iteration
                    continue
                    ;;
                p|P)
                    # Toggle process analysis view
                    if [[ "$SHOW_PROCESS_VIEW" == true ]]; then
                        SHOW_PROCESS_VIEW=false
                    else
                        SHOW_PROCESS_VIEW=true
                    fi
                    continue
                    ;;
            esac
        fi
    done
}

main "$@"
