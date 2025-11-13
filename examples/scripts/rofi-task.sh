#!/bin/bash

# Rofi interface for current-taskd
# Usage: rofi-task.sh [set|get|menu]

CURRENT_TASKD="${CURRENT_TASKD:-current-taskd}"

case "$1" in
    "set")
        # Interactive task setting
        TASK=$(rofi -dmenu -p "Set task:" -theme-str 'window {width: 50%;}')
        if [ -n "$TASK" ]; then
            $CURRENT_TASKD set "$TASK"
            notify-send -t 2000 "Task Set" "$TASK" 2>/dev/null || true
        fi
        ;;
        
    "get")
        # Show current task
        TASK=$($CURRENT_TASKD get)
        if [ "$TASK" = "No current task set" ]; then
            rofi -e "No current task set"
        else
            rofi -e "Current task: $TASK"
        fi
        ;;
        
    "menu"|"")
        # Main menu
        CURRENT_TASK=$($CURRENT_TASKD get)
        if [ "$CURRENT_TASK" = "No current task set" ]; then
            CURRENT_DISPLAY="No task set"
        else
            CURRENT_DISPLAY="Current: $CURRENT_TASK"
        fi
        
        CHOICE=$(echo -e "Set new task\nShow current task\nClear task\n---\n$CURRENT_DISPLAY" | \
                rofi -dmenu -p "Task Manager:" -theme-str 'window {width: 40%;}')
        
        case "$CHOICE" in
            "Set new task")
                "$0" set
                ;;
            "Show current task")
                "$0" get
                ;;
            "Clear task")
                $CURRENT_TASKD set ""
                notify-send -t 2000 "Task Cleared" "Current task has been cleared" 2>/dev/null || true
                ;;
        esac
        ;;
        
    *)
        echo "Usage: $0 {set|get|menu}"
        echo ""
        echo "Commands:"
        echo "  set   - Interactive task setting with rofi"
        echo "  get   - Show current task in rofi"
        echo "  menu  - Show task management menu"
        exit 1
        ;;
esac
