import telebot
from telebot import types
import httpx
from scrap import get_vessel_schedules, parse_vessel_data, get_current_date
from rich import print
import os
from dotenv import load_dotenv
from telebot.types import InlineKeyboardMarkup, InlineKeyboardButton, ReplyKeyboardMarkup, KeyboardButton
from datetime import datetime, timedelta
import json
from pathlib import Path
import traceback

# Load environment variables
load_dotenv()
TELEGRAM_TOKEN = os.getenv('TELEGRAM_TOKEN')

# Initialize bot
bot = telebot.TeleBot(TELEGRAM_TOKEN)

# Define headers and cookies from scrap.py
HEADERS = {
    'accept': '*/*',
    'accept-language': 'en-US,en;q=0.5',
    'content-type': 'application/json; charset=UTF-8',
    'origin': 'https://schedule.unifeeder.com',
    'referer': 'https://schedule.unifeeder.com/Softship.Schedule/default.aspx',
    'user-agent': 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/132.0.0.0 Safari/537.36',
    'x-requested-with': 'XMLHttpRequest'
}

# Store user states
user_states = {}

# Store user preferences
user_preferences = {}

# Add after other constants
DEFAULT_TIME_OFFSET = 0

def set_custom_date_range(user_id, start_date, end_date):
    """Store custom date range for a user"""
    if user_id not in user_preferences:
        user_preferences[user_id] = {}
    user_preferences[user_id]['date_range'] = {
        'start': start_date,
        'end': end_date
    }

def get_custom_date_range(user_id):
    """Get custom date range for a user if set"""
    if user_id in user_preferences and 'date_range' in user_preferences[user_id]:
        return user_preferences[user_id]['date_range']
    return None

# Add these constants after other constants
FAVORITES_FILE = 'user_favorites.json'

# Add these functions to manage favorites
def load_favorites():
    """Load favorites from file"""
    try:
        if Path(FAVORITES_FILE).exists():
            with open(FAVORITES_FILE, 'r') as f:
                return json.load(f)
        return {}
    except Exception as e:
        print(f"Error loading favorites: {e}")
        return {}

def save_favorites(favorites):
    """Save favorites to file"""
    try:
        with open(FAVORITES_FILE, 'w') as f:
            json.dump(favorites, f)
    except Exception as e:
        print(f"Error saving favorites: {e}")

def add_favorite(user_id, vessel_key, vessel_name):
    """Add a vessel as user's favorite (replacing any existing favorite)"""
    favorites = load_favorites()
    user_id = str(user_id)  # Convert to string for JSON compatibility
    
    # Store both the vessel key and display name
    favorites[user_id] = {
        'key': vessel_key,
        'display_name': vessel_name  # Changed from 'name' to 'display_name'
    }
    save_favorites(favorites)

def remove_favorite(user_id):
    """Remove user's favorite vessel"""
    favorites = load_favorites()
    user_id = str(user_id)
    
    if user_id in favorites:
        del favorites[user_id]
        save_favorites(favorites)
        return True
    return False

def get_user_favorite(user_id):
    """Get user's favorite vessel"""
    favorites = load_favorites()
    return favorites.get(str(user_id))

# Add after initializing the bot
def setup_menu_commands():
    """Setup bot commands menu"""
    bot.set_my_commands([
        telebot.types.BotCommand("start", "Start the bot and show main menu"),
        telebot.types.BotCommand("menu", "Show main menu"),
        telebot.types.BotCommand("vessels", "Browse available vessels"),
        telebot.types.BotCommand("check_favorite", "Check your favorite vessel's schedule"),
        telebot.types.BotCommand("addfav", "Add vessel as favorite by code"),
        telebot.types.BotCommand("setrange", "Set custom date range for schedules")
    ])

@bot.message_handler(commands=['menu'])
def show_menu(message):
    """Show main menu with all available actions"""
    keyboard = telebot.types.InlineKeyboardMarkup()
    
    # First row - vessel and schedule actions
    keyboard.row(
        telebot.types.InlineKeyboardButton("🔍 Search Vessels", callback_data="menu_vessels"),
        telebot.types.InlineKeyboardButton("📅 Favorite Schedule", callback_data="menu_check_favorite")
    )
    
    # Add Settings button
    keyboard.row(
        telebot.types.InlineKeyboardButton("⚙️ Settings", callback_data="menu_settings")
    )
    
    bot.reply_to(message, 
        "*Main Menu*\n"
        "Select an option:",
        parse_mode='MarkdownV2',
        reply_markup=keyboard
    )

@bot.callback_query_handler(func=lambda call: call.data == "menu_setrange")
def handle_set_range_menu(call):
    """Handle the Set Range menu option"""
    keyboard = telebot.types.InlineKeyboardMarkup()
    
    # Add date range options
    keyboard.row(
        telebot.types.InlineKeyboardButton("⏭️ Next 7 days", callback_data="range_next_7"),
        telebot.types.InlineKeyboardButton("⏮️ Previous 7 days", callback_data="range_prev_7")
    )
    keyboard.row(
        telebot.types.InlineKeyboardButton("📅 Next 30 days", callback_data="range_next_30"),
        telebot.types.InlineKeyboardButton("📅 Previous 30 days", callback_data="range_prev_30")
    )
    keyboard.row(
        telebot.types.InlineKeyboardButton("✏️ Custom range", callback_data="range_custom")
    )
    keyboard.row(
        telebot.types.InlineKeyboardButton("❌ Reset range", callback_data="range_reset"),
        telebot.types.InlineKeyboardButton("🔙 Back to Menu", callback_data="back_to_menu")
    )
    
    bot.edit_message_text(
        "*📅 Select Date Range*\n"
        "Choose a predefined range or set a custom one:",
        chat_id=call.message.chat.id,
        message_id=call.message.message_id,
        parse_mode='MarkdownV2',
        reply_markup=keyboard
    )

@bot.callback_query_handler(func=lambda call: call.data == "back_to_menu")
def handle_back_to_menu(call):
    """Handle the back to menu button"""
    keyboard = telebot.types.InlineKeyboardMarkup()
    keyboard.row(
        telebot.types.InlineKeyboardButton("🔍 Search Vessels", callback_data="menu_vessels"),
        telebot.types.InlineKeyboardButton("⭐ Favorites", callback_data="menu_favorites")
    )
    keyboard.row(
        telebot.types.InlineKeyboardButton("📅 Set Range", callback_data="menu_setrange")
    )
    
    bot.edit_message_text(
        "*Main Menu*\n"
        "Select an option:",
        chat_id=call.message.chat.id,
        message_id=call.message.message_id,
        parse_mode='MarkdownV2',
        reply_markup=keyboard
    )

@bot.callback_query_handler(func=lambda call: call.data == "menu_favorites")
def handle_favorites_menu(call):
    favorite = get_user_favorite(call.message.chat.id)
    
    if not favorite:
        keyboard = telebot.types.InlineKeyboardMarkup()
        keyboard.row(
            telebot.types.InlineKeyboardButton("🏠 Main Menu", callback_data="main_menu")
        )
        bot.edit_message_text(
            "⚠️ No favorite vessel set\\. Use *Search Vessels* to find and set a favorite vessel\\.",
            chat_id=call.message.chat.id,
            message_id=call.message.message_id,
            parse_mode='MarkdownV2',
            reply_markup=keyboard
        )
        return
    
    keyboard = telebot.types.InlineKeyboardMarkup()
    keyboard.row(
        telebot.types.InlineKeyboardButton(
            f"📅 View {favorite['display_name']} Schedule",
            callback_data=f"vessel_{favorite['key']}"
        )
    )
    keyboard.row(
        telebot.types.InlineKeyboardButton("🗑 Remove Favorite", callback_data="remove_favorite"),
        telebot.types.InlineKeyboardButton("🔙 Main Menu", callback_data="back_to_menu")
    )
    
    bot.edit_message_text(
        f"☆ *Your Favorite Vessel:* ☆\n"
        f"`{favorite['display_name']}`",
        chat_id=call.message.chat.id,
        message_id=call.message.message_id,
        parse_mode='MarkdownV2',
        reply_markup=keyboard
    )

def create_client():
    """Create an HTTP client with proper settings"""
    return httpx.Client(
        follow_redirects=True,
        timeout=30.0,
        headers=HEADERS
    )

# Global helper functions
def escape_markdown_v2(text):
    """Escape special characters for MarkdownV2 format"""
    special_chars = ['_', '*', '[', ']', '(', ')', '~', '`', '>', '#', '+', '-', '=', '|', '{', '}', '.', '!']
    for char in special_chars:
        text = text.replace(char, f'\\{char}')
    return text

def format_datetime(time_str, user_id=None):
    """Format datetime string to a more readable format with time offset"""
    try:
        # Get user's time offset preference
        time_offset = 0
        if user_id:
            prefs = get_user_preferences(user_id)
            time_offset = prefs.get('time_offset', DEFAULT_TIME_OFFSET)

        # Split the datetime string
        date_part, time_part = time_str.split(' ')
        
        # Apply time offset if needed
        if time_offset != 0:
            try:
                # Parse the time
                time_obj = datetime.strptime(time_part, '%H:%M:%S')
                # Apply offset
                time_obj = time_obj + timedelta(hours=time_offset)
                # Format back to string
                time_part = time_obj.strftime('%H:%M:%S')
            except ValueError:
                # If time parsing fails, keep original time
                pass
        
        # Escape special characters for MarkdownV2
        date_part = escape_markdown_v2(date_part)
        time_part = escape_markdown_v2(time_part)
        
        # Format date and time separately with markdown
        formatted_date = f"_{date_part}_"     # Single underscore for date (italic)
        formatted_time = f"`{time_part}`"    # Code block for time
        
        return f"{formatted_date} {formatted_time}"
    except:
        return escape_markdown_v2(time_str)

def calculate_separator_width(text_lines):
    """Calculate dynamic separator width based on longest line"""
    max_length = 0
    for line in text_lines:
        # Remove markdown formatting for accurate length
        clean_line = line.replace('*', '').replace('`', '').replace('│', '').replace('•', '').strip()
        if len(clean_line) > max_length:
            max_length = len(clean_line)
    # Minimum width of 20, maximum of 50 for readability
    return max(20, min(max_length, 50))

def calculate_stay_duration(arrival, departure):
    formats = ["%Y-%m-%d %H:%M:%S", "%d-%b-%Y %H:%M", "%d-%b-%Y%H:%M"]
    arr = dep = None
    for fmt in formats:
        try:
            arr = datetime.strptime(arrival, fmt)
            break
        except ValueError:
            continue
    for fmt in formats:
        try:
            dep = datetime.strptime(departure, fmt)
            break
        except ValueError:
            continue
    if not arr or not dep:
        return "?"
    duration = dep - arr
    total_minutes = int(duration.total_seconds() / 60)
    days = total_minutes // (24 * 60)
    remaining_minutes = total_minutes % (24 * 60)
    hours = remaining_minutes // 60
    minutes = remaining_minutes % 60
    if days > 0:
        return f"{days}d {hours}h {minutes}m" if minutes > 0 else f"{days}d {hours}h"
    if hours > 0:
        return f"{hours}h {minutes}m" if minutes > 0 else f"{hours}h"
    return f"{minutes}m"

def create_port_info(port_call, user_id=None):
    message = [
        f"📍 *{escape_markdown_v2(port_call['port_name'])}*",
        f"├ 🌊 Port: `{escape_markdown_v2(port_call['port_code'])}`",
        f"├ 🕒 Schedule:",
        f"│   • Arrival:  {format_datetime(port_call['arrival'], user_id)}",
        f"│   • Departure: {format_datetime(port_call['departure'], user_id)}",
        f"└ ⏱️ Stay: `{calculate_stay_duration(port_call['arrival'], port_call['departure'])}`"
    ]
    if port_call['terminals']:
        message.append("\n🏭 *Terminal Details:*")
        colors = ['🔴', '🟡', '🟢', '🔵', '🟣']
        for i, terminal in enumerate(port_call['terminals']):
            color = colors[i % len(colors)]
            terminal_stay = calculate_stay_duration(terminal['arrival'], terminal['departure'])
            
            # Build terminal info lines for width calculation
            terminal_lines = [
                f"{color} *{escape_markdown_v2(terminal['name'])}*",
                f"• Code: `{terminal['code']}`",
                f"• Arrival:   {format_datetime(terminal['arrival'], user_id)}",
                f"• Departure: {format_datetime(terminal['departure'], user_id)}",
                f"• Stay: {terminal_stay}"
            ]
            
            # Calculate dynamic separator width
            sep_width = calculate_separator_width(terminal_lines)
            
            message.append(
                f"┌{'─' * sep_width}┐\n"
                f"│ {color} *{escape_markdown_v2(terminal['name'])}*\n"
                f"│   • Code: `{terminal['code']}`\n"
                f"│   • Arrival:   {format_datetime(terminal['arrival'], user_id)}\n"
                f"│   • Departure: {format_datetime(terminal['departure'], user_id)}\n"
                f"│   • Stay: {terminal_stay}\n"
                f"└{'─' * sep_width}┘"
            )
    return "\n".join(message)

def create_schedule_message(favorite, port_infos, page=0, total_pages=1):
    vessel_name = escape_markdown_v2(favorite['display_name'])
    custom_range = get_custom_date_range(favorite.get('user_id'))
    
    header = [
        f"🚢 *{vessel_name}* Schedule",
    ]
    
    if custom_range:
        start_date = escape_markdown_v2(custom_range['start'])
        end_date = escape_markdown_v2(custom_range['end'])
        header.append(f"📅 Date Range: _{start_date}_ \\- _{end_date}_")
    
    header.append("═" * 35)
    
    # Add separators between port infos
    formatted_port_infos = []
    for i, port_info in enumerate(port_infos):
        formatted_port_infos.append(port_info)
        if i < len(port_infos) - 1:  # Don't add separator after the last entry
            formatted_port_infos.append("\n" + "─" * 35 + "\n")
    
    footer = []
    if total_pages > 1:
        footer = [
            "─" * 35,
            f"📄 _Page {page + 1} of {total_pages}_"
        ]
    
    return "\n".join(
        header +
        [""] +  # Empty line after header
        formatted_port_infos +
        (footer if footer else [])
    )

# Modify the callback handlers to ensure settings are saved and user is notified
PREFERENCES_DIR = 'user_preferences'

# Create preferences directory if it doesn't exist
os.makedirs(PREFERENCES_DIR, exist_ok=True)

def get_user_preferences(user_id):
    """Get user preferences from file"""
    try:
        prefs_file = os.path.join(PREFERENCES_DIR, f'user_{user_id}_prefs.json')
        print(f"DEBUG: Attempting to load preferences for user {user_id} from {prefs_file}")
        if os.path.exists(prefs_file):
            with open(prefs_file, 'r') as f:
                prefs = json.load(f)
                print(f"DEBUG: Loaded preferences: {prefs}")
                return prefs
        print(f"DEBUG: No preferences file found for user {user_id}")
        return {'time_offset': DEFAULT_TIME_OFFSET}  # Add default time offset
    except Exception as e:
        print(f"DEBUG: Error loading preferences: {str(e)}")
        return {'time_offset': DEFAULT_TIME_OFFSET}

def save_user_preferences(user_id, preferences):
    """Save user preferences to file"""
    try:
        prefs_file = os.path.join(PREFERENCES_DIR, f'user_{user_id}_prefs.json')
        print(f"DEBUG: Saving preferences for user {user_id} to {prefs_file}")
        print(f"DEBUG: Preferences to save: {preferences}")
        with open(prefs_file, 'w') as f:
            json.dump(preferences, f)
        print(f"DEBUG: Successfully saved preferences")
        return True
    except Exception as e:
        print(f"DEBUG: Error saving preferences: {str(e)}")
        return False

@bot.callback_query_handler(func=lambda call: call.data == "menu_settings")
def handle_settings_menu(call):
    """Show settings menu"""
    print(f"DEBUG: Showing settings menu for user {call.message.chat.id}")
    keyboard = telebot.types.InlineKeyboardMarkup()
    
    # Get current selections
    user_id = call.message.chat.id
    prefs = get_user_preferences(user_id)
    current_days = prefs.get('default_range', '3')
    current_offset = prefs.get('time_offset', DEFAULT_TIME_OFFSET)
    
    # Add schedule range buttons (including 2-day option)
    keyboard.row(
        telebot.types.InlineKeyboardButton(
            "✅ 3 Days" if current_days == '3' else "3 Days",
            callback_data="settings_range_3"
        ),
        telebot.types.InlineKeyboardButton(
            "✅ 2 Days" if current_days == '2' else "2 Days",
            callback_data="settings_range_2"
        ),
        telebot.types.InlineKeyboardButton(
            "✅ 7 Days" if current_days == '7' else "7 Days",
            callback_data="settings_range_7"
        )
    )
    
    # Add time offset button
    offset_text = f"+{current_offset}" if current_offset >= 0 else str(current_offset)
    keyboard.row(
        telebot.types.InlineKeyboardButton(
            f"🕒 Time Offset ({offset_text})",
            callback_data="settings_time_offset"
        )
    )
    
    keyboard.row(
        telebot.types.InlineKeyboardButton("🔙 Back", callback_data="main_menu")
    )
    
    try:
        bot.edit_message_text(
            "⚙️ *Settings*\n"
            "Select default schedule range or adjust time offset:",
            chat_id=call.message.chat.id,
            message_id=call.message.message_id,
            reply_markup=keyboard,
            parse_mode='MarkdownV2'
        )
    except Exception as e:
        print(f"DEBUG: Error updating settings menu: {str(e)}")

@bot.callback_query_handler(func=lambda call: call.data.startswith("settings_range_"))
def handle_settings_range(call):
    """Handle settings range selection"""
    try:
        print(f"DEBUG: Received settings range callback: {call.data}")
        user_id = call.message.chat.id
        selected_days = call.data.split('_')[-1]  # Get '3' or '7'
        print(f"DEBUG: Selected days: {selected_days} for user {user_id}")
        
        # Save the selection
        prefs = get_user_preferences(user_id)
        print(f"DEBUG: Current preferences before update: {prefs}")
        prefs['default_range'] = selected_days
        print(f"DEBUG: Updated preferences: {prefs}")
        
        if save_user_preferences(user_id, prefs):
            # Create keyboard with updated selection
            keyboard = telebot.types.InlineKeyboardMarkup()
            print(f"DEBUG: Creating keyboard markup")
            keyboard.row(
                telebot.types.InlineKeyboardButton(
                    "✅ 3 Days" if selected_days == '3' else "3 Days",
                    callback_data="settings_range_3"
                )
            )
            keyboard.row(
                telebot.types.InlineKeyboardButton(
                    "✅ 7 Days" if selected_days == '7' else "7 Days",
                    callback_data="settings_range_7"
                )
            )
            keyboard.row(
                telebot.types.InlineKeyboardButton("🔙 Back", callback_data="main_menu")
            )
            
            print(f"DEBUG: Updating message text for user {user_id}")
            try:
                # Update message with success notification
                bot.edit_message_text(
                    f"*⚙️ Settings*\n✅ Default range set to *{selected_days} days*\n\nSelect default schedule range:",
                    chat_id=user_id,
                    message_id=call.message.message_id,
                    reply_markup=keyboard,
                    parse_mode='MarkdownV2'
                )
                print(f"DEBUG: Message updated successfully")
                
                # Show confirmation popup
                bot.answer_callback_query(
                    call.id,
                    f"✅ Default range set to {selected_days} days",
                    show_alert=True
                )
            except Exception as msg_error:
                print(f"DEBUG: Error updating message: {str(msg_error)}")
                bot.answer_callback_query(call.id, "⚠️ Error updating display")
        else:
            print("DEBUG: Failed to save preferences")
            bot.answer_callback_query(
                call.id,
                "⚠️ Failed to save settings",
                show_alert=True
            )
            
    except Exception as e:
        print(f"DEBUG: Error in settings: {str(e)}")
        print(f"DEBUG: Full traceback: {traceback.format_exc()}")
        bot.answer_callback_query(
            call.id,
            "⚠️ Error updating settings",
            show_alert=True
        )

@bot.callback_query_handler(func=lambda call: call.data == "main_menu")
def handle_main_menu(call):
    """Handle going back to main menu from settings"""
    show_menu(call.message)

@bot.callback_query_handler(func=lambda call: call.data == "menu_vessels")
def handle_vessels_menu(call):
    """Handle the Vessels menu option"""
    bot.edit_message_text(
        "Fetching vessels...",
        chat_id=call.message.chat.id,
        message_id=call.message.message_id
    )
    show_vessels(call.message)

@bot.callback_query_handler(func=lambda call: call.data == "back_to_vessels")
def handle_back_to_vessels(call):
    """Handle the back to vessels button"""
    show_vessels(call.message)

@bot.callback_query_handler(func=lambda call: call.data.startswith("vessel_"))
def handle_vessel(call):
    """Handle vessel selection"""
    vessel_key = call.data.split('_')[1]
    vessel_name = call.data.split('_', 2)[2] if '_' in call.data[7:] else "Unknown Vessel"
    
    keyboard = telebot.types.InlineKeyboardMarkup()
    
    # Only show Add to Favorites and back buttons
    keyboard.row(
        telebot.types.InlineKeyboardButton("⭐ Add to Favorites", callback_data=f"fav_{vessel_key}")
    )
    keyboard.row(
        telebot.types.InlineKeyboardButton("🔙 Back to List", callback_data="back_to_vessels")
    )
    keyboard.row(
        telebot.types.InlineKeyboardButton("🏠 Back to Menu", callback_data="main_menu")
    )
    
    bot.edit_message_text(
        f"*Selected Vessel:* {escape_markdown_v2(vessel_name)}\n"
        "Choose an action:",
        chat_id=call.message.chat.id,
        message_id=call.message.message_id,
        parse_mode='MarkdownV2',
        reply_markup=keyboard
    )

@bot.callback_query_handler(func=lambda call: call.data.startswith("fav_"))
def handle_favorite(call):
    """Handle favorite vessel selection"""
    _, vessel_key = call.data.split('_', 1)
    add_favorite(call.message.chat.id, vessel_key, vessel_key)
    bot.answer_callback_query(call.id, "Set as favorite vessel! ⭐")

@bot.callback_query_handler(func=lambda call: call.data == "remove_favorite")
def handle_remove_favorite(call):
    """Handle remove favorite vessel"""
    if remove_favorite(call.message.chat.id):
        bot.answer_callback_query(call.id, "Favorite vessel removed")
        bot.edit_message_text(
            "You don't have a favorite vessel now.\nUse /vessels to browse vessels and add one to favorites.",
            chat_id=call.message.chat.id,
            message_id=call.message.message_id
        )
    else:
        bot.answer_callback_query(call.id, "Error removing favorite")

@bot.callback_query_handler(func=lambda call: call.data.startswith("quickrange_"))
def handle_quick_range(call):
    """Handle quick range selection"""
    vessel_key, days = call.data.split('_')[1:]
    bot.answer_callback_query(call.id, f"Quick range set to {days} days")
    bot.edit_message_text(
        f"Fetching schedule for {vessel_key} in the next {days} days...",
        chat_id=call.message.chat.id,
        message_id=call.message.message_id
    )
    with create_client() as client:
        try:
            # Establish session first
            client.get('https://schedule.unifeeder.com/Softship.Schedule/default.aspx')
            
            today = datetime.now()
            start_date = today
            end_date = today + timedelta(days=int(days))
            schedules = get_vessel_schedules(client, vessel_key, {'start': start_date.strftime('%d/%m/%Y'), 'end': end_date.strftime('%d/%m/%Y')})
            
            if schedules:
                port_infos = [create_port_info(schedule, call.message.chat.id) for schedule in schedules]
                message_text = "\n\n".join(port_infos)
                
                bot.edit_message_text(
                    message_text,
                    chat_id=call.message.chat.id,
                    message_id=call.message.message_id,
                    parse_mode='MarkdownV2'
                )
            else:
                bot.edit_message_text(
                    "Sorry, could not fetch schedule. Please try again later.",
                    chat_id=call.message.chat.id,
                    message_id=call.message.message_id
                )
        except Exception as e:
            print(f"Error in handle_quick_range: {e}")
            bot.edit_message_text(
                "Error fetching schedule. Please try again later.",
                chat_id=call.message.chat.id,
                message_id=call.message.message_id
            )

@bot.callback_query_handler(func=lambda call: call.data.startswith("schedule_"))
def handle_schedule(call):
    """Handle schedule selection"""
    vessel_key = call.data.split('_')[1]
    bot.edit_message_text(
        f"Fetching schedule for {vessel_key}...",
        chat_id=call.message.chat.id,
        message_id=call.message.message_id
    )
    with create_client() as client:
        try:
            # Establish session first
            client.get('https://schedule.unifeeder.com/Softship.Schedule/default.aspx')
            
            custom_range = get_custom_date_range(call.message.chat.id)
            date_range = user_states.get(call.message.chat.id, {}).get('date_range', custom_range)
            schedules = get_vessel_schedules(client, vessel_key, date_range)
            
            if schedules:
                # Remove duplicates based on all port and terminal data
                unique_schedules = []
                seen = set()
                
                for schedule in schedules:
                    # Create a more comprehensive key that includes all terminal data
                    terminals_key = tuple(
                        (t['code'], t['arrival'], t['departure'])
                        for t in sorted(schedule['terminals'], key=lambda x: x['code'])
                    )
                    schedule_key = (
                        schedule['port_code'],
                        schedule['arrival'],
                        schedule['departure'],
                        terminals_key
                    )
                    
                    if schedule_key not in seen:
                        seen.add(schedule_key)
                        unique_schedules.append(schedule)
                
                # Sort schedules by arrival time
                unique_schedules.sort(key=lambda x: x['arrival'])
                
                port_infos = [create_port_info(schedule, call.message.chat.id) for schedule in unique_schedules]
                message_text = "\n\n".join(port_infos)
                
                bot.edit_message_text(
                    message_text,
                    chat_id=call.message.chat.id,
                    message_id=call.message.message_id,
                    parse_mode='MarkdownV2'
                )
            else:
                bot.edit_message_text(
                    "Sorry, could not fetch schedule. Please try again later.",
                    chat_id=call.message.chat.id,
                    message_id=call.message.message_id
                )
        except Exception as e:
            print(f"Error in handle_schedule: {e}")
            bot.edit_message_text(
                "Error fetching schedule. Please try again later.",
                chat_id=call.message.chat.id,
                message_id=call.message.message_id
            )

@bot.message_handler(commands=['start'])
def start(message):
    """Send a message when the command /start is issued."""
    bot.reply_to(message, 
        'Welcome to Unifeeder Schedule Bot! 👋\n\n'
        '*Available commands:*\n'
        '/menu - Show main menu 📱\n'
        '/vessels - Browse all vessels 🚢\n'
        '/custom - Set custom date range 📅\n'
        '/favorite - View your favorite vessel ⭐\n'
        '/check_favorite - Check schedule for favorite vessel 📋\n'
        '/setrange - Set date range 📆\n\n'
        'Use /menu to access all features easily!',
        parse_mode='Markdown'
    )

@bot.message_handler(commands=['custom'])
def custom_date(message):
    """Handle custom date range setting"""
    markup = ReplyKeyboardMarkup(resize_keyboard=True, one_time_keyboard=True)
    today = datetime.now()  # Changed from fixed date to current date
    
    # Add buttons for quick date ranges
    markup.row(KeyboardButton('Last day'))
    markup.row(KeyboardButton('Next day'))
    markup.row(KeyboardButton('Last 3 days'))
    markup.row(KeyboardButton('Next 3 days'))
    markup.row(KeyboardButton('Custom range'))
    
    user_states[message.chat.id] = {'waiting_for': 'date_range'}
    
    bot.reply_to(message, 
        'Please select a date range or choose "Custom range" to enter specific dates:',
        reply_markup=markup
    )

@bot.message_handler(func=lambda message: user_states.get(message.chat.id, {}).get('waiting_for') == 'date_range')
def handle_date_range(message):
    chat_id = message.chat.id
    if message.text == 'Custom range':
        user_states[chat_id] = {
            'waiting_for': 'start_date',
            'date_range_type': 'Custom range'
        }
        bot.reply_to(message, 
            'Please enter the start date in DD/MM/YYYY format:',
            reply_markup=telebot.types.ReplyKeyboardRemove()
        )
    else:
        # Handle predefined ranges using current date
        today = datetime.now()
        if message.text == 'Last day':
            start_date = today - timedelta(days=1)
            end_date = today - timedelta(days=1)
            range_type = 'Last day'
        elif message.text == 'Next day':
            start_date = today
            end_date = today
            range_type = 'Next day'
        elif message.text == 'Last 3 days':
            start_date = today - timedelta(days=3)
            end_date = today
            range_type = 'Last 3 days'
        elif message.text == 'Next 3 days':
            start_date = today
            end_date = today + timedelta(days=3)
            range_type = 'Next 3 days'
        
        user_states[chat_id] = {
            'date_range': {
                'start': start_date.strftime('%d/%m/%Y'),
                'end': end_date.strftime('%d/%m/%Y'),
                'type': range_type
            }
        }
        set_custom_date_range(chat_id, start_date.strftime('%d/%m/%Y'), end_date.strftime('%d/%m/%Y'))
        bot.reply_to(message, 
            f'Selected range: *{range_type}*\n'
            f'From: `{start_date.strftime("%d/%m/%Y")}`\n'
            f'To: `{end_date.strftime("%d/%m/%Y")}`',
            parse_mode='Markdown',
            reply_markup=telebot.types.ReplyKeyboardRemove()
        )
        show_vessels(message)

@bot.message_handler(func=lambda message: user_states.get(message.chat.id, {}).get('waiting_for') == 'start_date')
def handle_start_date(message):
    try:
        start_date = datetime.strptime(message.text, '%d/%m/%Y')
        chat_id = message.chat.id
        user_states[chat_id].update({
            'start_date': start_date,
            'waiting_for': 'end_date'
        })
        bot.reply_to(message, 'Please enter the end date in DD/MM/YYYY format:')
    except ValueError:
        bot.reply_to(message, 'Invalid date format. Please use DD/MM/YYYY format:')

@bot.message_handler(func=lambda message: user_states.get(message.chat.id, {}).get('waiting_for') == 'end_date')
def handle_end_date(message):
    try:
        end_date = datetime.strptime(message.text, '%d/%m/%Y')
        chat_id = message.chat.id
        start_date = user_states[chat_id]['start_date']
        
        # Save the custom date range with type
        user_states[chat_id] = {
            'date_range': {
                'start': start_date.strftime('%d/%m/%Y'),
                'end': end_date.strftime('%d/%m/%Y'),
                'type': 'Custom range'  # Mark as custom range
            }
        }
        set_custom_date_range(chat_id, start_date.strftime('%d/%m/%Y'), end_date.strftime('%d/%m/%Y'))
        
        bot.reply_to(message, 
            f'Selected range: *Custom range*\n'
            f'From: `{start_date.strftime("%d/%m/%Y")}`\n'
            f'To: `{end_date.strftime("%d/%m/%Y")}`',
            parse_mode='Markdown'
        )
        show_vessels(message)
    except ValueError:
        bot.reply_to(message, 'Invalid date format. Please use DD/MM/YYYY format:')

def show_vessels(message):
    """Show available vessels as inline keyboard buttons."""
    with create_client() as client:
        try:
            # First establish session
            main_url = 'https://schedule.unifeeder.com/Softship.Schedule/default.aspx'
            client.get(main_url)
            
            url = 'https://schedule.unifeeder.com/Softship.Schedule/WebServices/GetVoyagesList.asmx/GetVesselsByVesselCompletionList'
            payload = {
                "company": "D2D",
                "currentDate": get_current_date(),
                "daysFrom": 14,
                "daysTo": 35,
                "prefixText": "*",
                "count": 100,
                "hideCode": True,
                "service": "",
                "cssClass": "ac-tab-T220-C200"
            }
            
            response = client.post(url, json=payload)
            
            if response.status_code == 200:
                raw_data = response.json()
                vessels = parse_vessel_data(raw_data)
                
                # Create inline keyboard
                markup = InlineKeyboardMarkup()
                row = []
                for i, vessel in enumerate(vessels):
                    if vessel['key'] != 'head':
                        row.append(InlineKeyboardButton(
                            text=vessel['display_name'],
                            callback_data=f"vessel_{vessel['key']}"
                        ))
                        if len(row) == 2:
                            markup.row(*row)
                            row = []
                
                if row:
                    markup.row(*row)
                
                bot.reply_to(message, 'Select a vessel to view its schedule:', reply_markup=markup)
            else:
                bot.reply_to(message, f'Sorry, failed to fetch vessels. Status code: {response.status_code}')
        except Exception as e:
            print(f"Error in show_vessels: {e}")
            bot.reply_to(message, "Error fetching vessels. Please try again later.")

@bot.message_handler(commands=['vessels'])
def vessels_command(message):
    """Show available vessels as inline keyboard buttons."""
    show_vessels(message)

@bot.message_handler(commands=['favorite'])
def show_favorite(message):
    """Show user's favorite vessel"""
    favorite = get_user_favorite(message.chat.id)
    
    if not favorite:
        keyboard = telebot.types.InlineKeyboardMarkup()
        keyboard.row(
            telebot.types.InlineKeyboardButton("🏠 Main Menu", callback_data="main_menu")
        )
        bot.reply_to(message, "You don't have a favorite vessel yet.\n"
                             "Use /vessels to browse vessels and add one to favorites.",
                             reply_markup=keyboard)
        return
    
    # Create inline keyboard with the favorite vessel
    markup = InlineKeyboardMarkup()
    markup.row(
        InlineKeyboardButton(text=favorite['display_name'], callback_data=f"vessel_{favorite['key']}"),  # Changed from 'name' to 'display_name'
        InlineKeyboardButton(text="❌", callback_data="remove_favorite")
    )
    
    bot.reply_to(message, "Your favorite vessel:", reply_markup=markup)

@bot.message_handler(commands=['check_favorite'])
def check_favorite_schedule(message):
    """Show schedule for favorite vessel"""
    favorite = get_user_favorite(message.chat.id)
    
    if not favorite:
        keyboard = telebot.types.InlineKeyboardMarkup()
        keyboard.row(
            telebot.types.InlineKeyboardButton("🏠 Main Menu", callback_data="main_menu")
        )
        bot.reply_to(message, "You don't have a favorite vessel yet.\n"
                             "Use /vessels to browse vessels and add one to favorites.",
                             reply_markup=keyboard)
        return
    
    bot.reply_to(message, f"Fetching schedule for {favorite['display_name']}...")
    
    with create_client() as client:
        try:
            # Get user's preferred date range from settings
            prefs = get_user_preferences(message.chat.id)
            days = prefs.get('default_range', '3')  # Default to 3 days if not set
            
            # Calculate date range
            today = datetime.now()
            start_date = today - timedelta(days=1)  # Include yesterday to catch ongoing voyages
            end_date = today + timedelta(days=int(days))
            
            # Format dates for the API
            date_range = {
                'start': start_date.strftime('%d/%m/%Y'),
                'end': end_date.strftime('%d/%m/%Y')
            }
            
            schedules = get_vessel_schedules(client, favorite['key'], date_range)
            
            if schedules:
                # Remove duplicates based on all port and terminal data
                unique_schedules = []
                seen = set()
                
                for schedule in schedules:
                    # Create a more comprehensive key that includes all terminal data
                    terminals_key = tuple(
                        (t['code'], t['arrival'], t['departure'])
                        for t in sorted(schedule['terminals'], key=lambda x: x['code'])
                    )
                    schedule_key = (
                        schedule['port_code'],
                        schedule['arrival'],
                        schedule['departure'],
                        terminals_key
                    )
                    
                    if schedule_key not in seen:
                        seen.add(schedule_key)
                        unique_schedules.append(schedule)
                
                # Sort schedules by arrival time
                unique_schedules.sort(key=lambda x: x['arrival'])
                
                # Create port infos for all schedules
                port_infos = [create_port_info(schedule, message.chat.id) for schedule in unique_schedules]
                
                # Adjust page size based on date range
                PAGE_SIZE = 3 if days == '7' else 5  # Show fewer entries per page for 7-day view
                total_pages = (len(port_infos) + PAGE_SIZE - 1) // PAGE_SIZE
                current_page = 0  # Start with first page
                
                # Get the port infos for the current page
                start_idx = current_page * PAGE_SIZE
                end_idx = min(start_idx + PAGE_SIZE, len(port_infos))
                current_port_infos = port_infos[start_idx:end_idx]
                
                message_text = create_schedule_message(favorite, current_port_infos, current_page, total_pages)
                
                keyboard = telebot.types.InlineKeyboardMarkup()
                
                # Add navigation buttons if there are multiple pages
                if total_pages > 1:
                    nav_buttons = []
                    if current_page > 0:
                        nav_buttons.append(
                            telebot.types.InlineKeyboardButton("⬅️", callback_data=f"favorite_schedule_page_{current_page-1}")
                        )
                    nav_buttons.append(
                        telebot.types.InlineKeyboardButton(f"📄 {current_page + 1}/{total_pages}", callback_data="noop")
                    )
                    if current_page < total_pages - 1:
                        nav_buttons.append(
                            telebot.types.InlineKeyboardButton("➡️", callback_data=f"favorite_schedule_page_{current_page+1}")
                        )
                    keyboard.row(*nav_buttons)
                
                keyboard.row(
                    telebot.types.InlineKeyboardButton("🔄 Refresh", callback_data="menu_check_favorite")
                )
                keyboard.row(
                    telebot.types.InlineKeyboardButton("🏠 Main Menu", callback_data="main_menu")
                )
                
                bot.send_message(
                    chat_id=message.chat.id,
                    text=message_text,
                    parse_mode='MarkdownV2',
                    disable_web_page_preview=True,
                    reply_markup=keyboard
                )
            else:
                bot.send_message(
                    chat_id=message.chat.id,
                    text="No schedules found for this vessel in the selected date range\\.",
                    parse_mode='MarkdownV2'
                )
        except Exception as e:
            print(f"Error fetching schedule: {str(e)}")
            bot.send_message(
                chat_id=message.chat.id,
                text="❌ Error fetching vessel schedule\\. Please try again\\.",
                parse_mode='MarkdownV2'
            )

@bot.callback_query_handler(func=lambda call: call.data.startswith("favorite_schedule_page_"))
def handle_favorite_schedule_page(call):
    try:
        user_id = call.message.chat.id
        favorite = get_user_favorite(user_id)
        
        if not favorite:
            bot.answer_callback_query(call.id, "❌ No favorite vessel set")
            return
            
        # Extract page number from callback data
        current_page = int(call.data.split('_')[-1])
        
        with create_client() as client:
            # Get user's preferred date range from settings
            prefs = get_user_preferences(user_id)
            days = prefs.get('default_range', '3')  # Default to 3 days if not set
            
            # Calculate date range
            today = datetime.now()
            start_date = today - timedelta(days=1)  # Include yesterday to catch ongoing voyages
            end_date = today + timedelta(days=int(days))
            
            # Format dates for the API
            date_range = {
                'start': start_date.strftime('%d/%m/%Y'),
                'end': end_date.strftime('%d/%m/%Y')
            }
            
            # Get schedules
            schedules = get_vessel_schedules(client, favorite['key'], date_range)
            
            if schedules:
                # Remove duplicates based on all port and terminal data
                unique_schedules = []
                seen = set()
                
                for schedule in schedules:
                    # Create a more comprehensive key that includes all terminal data
                    terminals_key = tuple(
                        (t['code'], t['arrival'], t['departure'])
                        for t in sorted(schedule['terminals'], key=lambda x: x['code'])
                    )
                    schedule_key = (
                        schedule['port_code'],
                        schedule['arrival'],
                        schedule['departure'],
                        terminals_key
                    )
                    
                    if schedule_key not in seen:
                        seen.add(schedule_key)
                        unique_schedules.append(schedule)
                
                # Sort schedules by arrival time
                unique_schedules.sort(key=lambda x: x['arrival'])
                
                # Create port infos for all schedules
                port_infos = [create_port_info(schedule, user_id) for schedule in unique_schedules]
                
                # Adjust page size based on date range
                PAGE_SIZE = 3 if days == '7' else 5  # Show fewer entries per page for 7-day view
                total_pages = (len(port_infos) + PAGE_SIZE - 1) // PAGE_SIZE
                
                # Ensure current page is within bounds
                current_page = max(0, min(current_page, total_pages - 1))
                
                # Get the port infos for the current page
                start_idx = current_page * PAGE_SIZE
                end_idx = min(start_idx + PAGE_SIZE, len(port_infos))
                current_port_infos = port_infos[start_idx:end_idx]
                
                message_text = create_schedule_message(favorite, current_port_infos, current_page, total_pages)
                
                keyboard = telebot.types.InlineKeyboardMarkup()
                
                # Add navigation buttons if there are multiple pages
                if total_pages > 1:
                    nav_buttons = []
                    if current_page > 0:
                        nav_buttons.append(
                            telebot.types.InlineKeyboardButton("⬅️", callback_data=f"favorite_schedule_page_{current_page-1}")
                        )
                    nav_buttons.append(
                        telebot.types.InlineKeyboardButton(f"📄 {current_page + 1}/{total_pages}", callback_data="noop")
                    )
                    if current_page < total_pages - 1:
                        nav_buttons.append(
                            telebot.types.InlineKeyboardButton("➡️", callback_data=f"favorite_schedule_page_{current_page+1}")
                        )
                    keyboard.row(*nav_buttons)
                
                keyboard.row(
                    telebot.types.InlineKeyboardButton("🔄 Refresh", callback_data="menu_check_favorite")
                )
                keyboard.row(
                    telebot.types.InlineKeyboardButton("🏠 Main Menu", callback_data="main_menu")
                )
                
                bot.edit_message_text(
                    message_text,
                    chat_id=user_id,
                    message_id=call.message.message_id,
                    parse_mode='MarkdownV2',
                    reply_markup=keyboard
                )
            else:
                bot.answer_callback_query(call.id, "❌ No schedules found")
                
    except Exception as e:
        print(f"Error in handle_favorite_schedule_page: {str(e)}")
        bot.answer_callback_query(call.id, "❌ Error loading page")

@bot.message_handler(commands=['setrange'])
def set_range_command(message):
    """Handle the /setrange command"""
    keyboard = telebot.types.InlineKeyboardMarkup()
    keyboard.row(
        telebot.types.InlineKeyboardButton("Next 3 Days", callback_data="range_next_3"),
        telebot.types.InlineKeyboardButton("Next 7 Days", callback_data="range_next_7")
    )
    keyboard.row(
        telebot.types.InlineKeyboardButton("Next 30 Days", callback_data="range_next_30"),
        telebot.types.InlineKeyboardButton("Reset Filter ❌", callback_data="range_reset")
    )
    
    bot.reply_to(message, 
        "*Select date range:*\n"
        "Choose a predefined range or reset filter:",
        parse_mode='MarkdownV2',
        reply_markup=keyboard
    )

@bot.callback_query_handler(func=lambda call: call.data.startswith('range_'))
def handle_range_callback(call):
    """Handle range selection callbacks"""
    chat_id = call.message.chat.id
    range_type = call.data.replace('range_', '')
    
    if range_type == 'reset':
        reset_custom_date_range(chat_id)
        bot.answer_callback_query(call.id, "Date filter cleared")
        bot.edit_message_text(
            "🗑 *Date filter cleared*\n"
            "Showing all available schedules",
            chat_id=chat_id,
            message_id=call.message.message_id,
            parse_mode='MarkdownV2'
        )
        return
    
    today = datetime.now().replace(hour=0, minute=0, second=0, microsecond=0)
    
    # Get user's preferred range from settings
    prefs = get_user_preferences(chat_id)
    default_range = prefs.get('default_range', '3')  # Default to 3 days if not set
    
    range_config = {
        'next_3': (-3, 3, "Next 3 Days"),  # Changed from (0, 3) to (-1, 2) to include today
        'next_7': (-2, 7, "Next 7 Days"),  # Changed from (0, 7) to (-1, 6) to include today
        'next_30': (-1, 29, "Next 30 Days")  # Changed from (0, 30) to (-1, 29) to include today
    }
    
    # If using a preset range (next_3, next_7), override with user's preference
    if range_type in ['next_3', 'next_7']:
        range_type = f'next_{default_range}'
    
    if range_type not in range_config:
        bot.answer_callback_query(call.id, "Invalid range selection")
        return

    days_start, days_end, range_name = range_config[range_type]
    start_date = today + timedelta(days=days_start)
    end_date = today + timedelta(days=days_end)

    # Store the date range
    user_states[chat_id] = {
        'date_range': {
            'start': start_date.strftime('%d/%m/%Y'),
            'end': end_date.strftime('%d/%m/%Y'),
            'type': range_name
        }
    }
    set_custom_date_range(chat_id, start_date.strftime('%d/%m/%Y'), end_date.strftime('%d/%m/%Y'))
    
    # Automatically refresh favorite vessel schedule
    favorite = get_user_favorite(chat_id)
    if favorite:
        with create_client() as client:
            try:
                client.get('https://schedule.unifeeder.com/Softship.Schedule/default.aspx')
                schedules = get_vessel_schedules(client, favorite['key'], user_states[chat_id]['date_range'])
                
                if schedules:
                    # Remove duplicates based on all port and terminal data
                    unique_schedules = []
                    seen = set()
                    
                    for schedule in schedules:
                        # Create a more comprehensive key that includes all terminal data
                        terminals_key = tuple(
                            (t['code'], t['arrival'], t['departure'])
                            for t in sorted(schedule['terminals'], key=lambda x: x['code'])
                        )
                        schedule_key = (
                            schedule['port_code'],
                            schedule['arrival'],
                            schedule['departure'],
                            terminals_key
                        )
                        
                        if schedule_key not in seen:
                            seen.add(schedule_key)
                            unique_schedules.append(schedule)
                    
                    # Sort schedules by arrival time
                    unique_schedules.sort(key=lambda x: x['arrival'])
                    
                    port_infos = [create_port_info(schedule, chat_id) for schedule in unique_schedules]
                    message_text = create_schedule_message(favorite, port_infos)
                    
                    bot.edit_message_text(
                        message_text,
                        chat_id=chat_id,
                        message_id=call.message.message_id,
                        parse_mode='MarkdownV2'
                    )
                else:
                    bot.edit_message_text(
                        f"📭 No schedules found for {favorite['display_name']} in this date range",
                        chat_id=chat_id,
                        message_id=call.message.message_id
                    )
            except Exception as e:
                print(f"Error refreshing schedule: {e}")
                bot.answer_callback_query(call.id, "Error updating schedule")
    else:
        bot.edit_message_text(
            "⚠️ No favorite vessel set",
            chat_id=chat_id,
            message_id=call.message.message_id
        )

@bot.message_handler(func=lambda message: get_user_state(message.chat.id) == 'waiting_for_dates')
def handle_custom_dates(message):
    """Handle custom date input"""
    chat_id = message.chat.id
    try:
        # Parse the dates
        start_str, end_str = message.text.split()
        start_date = datetime.strptime(start_str, '%d/%m/%Y')
        end_date = datetime.strptime(end_str, '%d/%m/%Y')
        
        # Store the date range
        user_states[chat_id] = {
            'date_range': {
                'start': start_date.strftime('%d/%m/%Y'),
                'end': end_date.strftime('%d/%m/%Y'),
                'type': 'Custom range'
            }
        }
        set_custom_date_range(chat_id, start_str, end_str)
        
        # Create keyboard with back button
        keyboard = telebot.types.InlineKeyboardMarkup()
        keyboard.row(
            telebot.types.InlineKeyboardButton("🔙 Back to Date Range", callback_data="menu_setrange")
        )
        
        bot.reply_to(
            message,
            f'*Selected range: Custom*\n'
            f'From: `{start_str}`\n'
            f'To: `{end_str}`',
            parse_mode='MarkdownV2',
            reply_markup=keyboard
        )
    except (ValueError, IndexError):
        bot.reply_to(
            message,
            "❌ *Invalid date format\\!*\n"
            "Please use DD/MM/YYYY format\\.\n"
            "Example: `01/02/2025 28/02/2025`",
            parse_mode='MarkdownV2'
        )

def get_user_state(user_id):
    """Get the current state for a user"""
    return user_states.get(user_id, {}).get('state', None)

def set_user_state(user_id, state):
    """Set the current state for a user"""
    if user_id not in user_states:
        user_states[user_id] = {}
    user_states[user_id]['state'] = state

@bot.callback_query_handler(func=lambda call: call.data == "menu_check_favorite")
def handle_check_favorite(call):
    """Handle checking favorite vessel schedule"""
    user_id = call.message.chat.id
    favorite = get_user_favorite(user_id)
    
    if not favorite:
        keyboard = telebot.types.InlineKeyboardMarkup()
        keyboard.row(
            telebot.types.InlineKeyboardButton("🏠 Main Menu", callback_data="main_menu")
        )
        bot.edit_message_text(
            "⚠️ No favorite vessel set\\. Use *Search Vessels* to find and set a favorite vessel\\.",
            chat_id=user_id,
            message_id=call.message.message_id,
            parse_mode='MarkdownV2',
            reply_markup=keyboard
        )
        return
    
    bot.edit_message_text(
        f"Fetching schedule for {escape_markdown_v2(favorite.get('display_name', favorite['key']))}\\.\\.\\.",
        chat_id=user_id,
        message_id=call.message.message_id,
        parse_mode='MarkdownV2'
    )
    
    with create_client() as client:
        try:
            # Get user's preferred date range from settings
            prefs = get_user_preferences(user_id)
            days = prefs.get('default_range', '3')  # Default to 3 days if not set
            
            # Calculate date range
            today = datetime.now()
            start_date = today - timedelta(days=1)  # Include yesterday to catch ongoing voyages
            end_date = today + timedelta(days=int(days))
            
            # Format dates for the API
            date_range = {
                'start': start_date.strftime('%d/%m/%Y'),
                'end': end_date.strftime('%d/%m/%Y')
            }
            
            # Get schedules using scrap.py's function
            schedules = get_vessel_schedules(client, favorite['key'], date_range)
            
            if schedules:
                # Remove duplicates based on all port and terminal data
                unique_schedules = []
                seen = set()
                
                for schedule in schedules:
                    # Create a more comprehensive key that includes all terminal data
                    terminals_key = tuple(
                        (t['code'], t['arrival'], t['departure'])
                        for t in sorted(schedule['terminals'], key=lambda x: x['code'])
                    )
                    schedule_key = (
                        schedule['port_code'],
                        schedule['arrival'],
                        schedule['departure'],
                        terminals_key
                    )
                    
                    if schedule_key not in seen:
                        seen.add(schedule_key)
                        unique_schedules.append(schedule)
                
                # Sort schedules by arrival time
                unique_schedules.sort(key=lambda x: x['arrival'])
                
                # Create port infos for all schedules
                port_infos = [create_port_info(schedule, user_id) for schedule in unique_schedules]
                
                # Split port infos into pages of 5 entries each
                PAGE_SIZE = 5
                total_pages = (len(port_infos) + PAGE_SIZE - 1) // PAGE_SIZE
                current_page = 0
                
                # Get the port infos for the current page
                start_idx = current_page * PAGE_SIZE
                end_idx = min(start_idx + PAGE_SIZE, len(port_infos))
                current_port_infos = port_infos[start_idx:end_idx]
                
                message_text = create_schedule_message(favorite, current_port_infos, current_page, total_pages)
                
                keyboard = telebot.types.InlineKeyboardMarkup()
                
                # Add navigation buttons if there are multiple pages
                if total_pages > 1:
                    nav_buttons = []
                    if current_page > 0:
                        nav_buttons.append(
                            telebot.types.InlineKeyboardButton("⬅️", callback_data=f"favorite_schedule_page_{current_page-1}")
                        )
                    nav_buttons.append(
                        telebot.types.InlineKeyboardButton(f"📄 {current_page + 1}/{total_pages}", callback_data="noop")
                    )
                    if current_page < total_pages - 1:
                        nav_buttons.append(
                            telebot.types.InlineKeyboardButton("➡️", callback_data=f"favorite_schedule_page_{current_page+1}")
                        )
                    keyboard.row(*nav_buttons)
                
                keyboard.row(
                    telebot.types.InlineKeyboardButton("🔄 Refresh", callback_data="menu_check_favorite")
                )
                keyboard.row(
                    telebot.types.InlineKeyboardButton("🏠 Main Menu", callback_data="main_menu")
                )
                
                bot.edit_message_text(
                    message_text,
                    chat_id=user_id,
                    message_id=call.message.message_id,
                    parse_mode='MarkdownV2',
                    reply_markup=keyboard
                )
            else:
                keyboard = telebot.types.InlineKeyboardMarkup()
                keyboard.row(
                    telebot.types.InlineKeyboardButton("🔄 Refresh", callback_data="menu_check_favorite"),
                    telebot.types.InlineKeyboardButton("📅 Try 7 Days", callback_data="try_7_days")
                )
                keyboard.row(
                    telebot.types.InlineKeyboardButton("🏠 Main Menu", callback_data="main_menu")
                )
                
                date_range_text = f"{date_range['start']} to {date_range['end']}"
                bot.edit_message_text(
                    f"📭 No schedules found for {escape_markdown_v2(favorite.get('display_name', favorite['key']))}\n"
                    f"Date range: {escape_markdown_v2(date_range_text)}\n\n"
                    "Try refreshing or expanding the date range in Settings\\.",
                    chat_id=user_id,
                    message_id=call.message.message_id,
                    parse_mode='MarkdownV2',
                    reply_markup=keyboard
                )
        except Exception as e:
            print(f"Error fetching favorite schedule: {str(e)}")
            print(f"Full error: {traceback.format_exc()}")
            keyboard = telebot.types.InlineKeyboardMarkup()
            keyboard.row(
                telebot.types.InlineKeyboardButton("🔄 Try Again", callback_data="menu_check_favorite")
            )
            keyboard.row(
                telebot.types.InlineKeyboardButton("🏠 Main Menu", callback_data="main_menu")
            )
            bot.edit_message_text(
                "⚠️ Error fetching schedule\\. Please try again\\.",
                chat_id=user_id,
                message_id=call.message.message_id,
                parse_mode='MarkdownV2',
                reply_markup=keyboard
            )

@bot.callback_query_handler(func=lambda call: call.data == "try_7_days")
def handle_try_7_days(call):
    """Quick switch to 7-day view"""
    user_id = call.message.chat.id
    
    # Update user preferences to 7 days
    prefs = get_user_preferences(user_id)
    prefs['default_range'] = '7'
    save_user_preferences(user_id, prefs)
    
    # Refresh the schedule with new range
    handle_check_favorite(call)

@bot.message_handler(commands=['addfav'])
def add_favorite_command(message):
    """Add a vessel as favorite using vessel code
    Usage: /addfav <vessel_code>
    Example: /addfav UNIF001"""
    try:
        # Split message into command and vessel code
        parts = message.text.split()
        if len(parts) != 2:
            bot.reply_to(message, 
                "⚠️ Please provide the vessel code.\n"
                "Usage: /addfav <vessel_code>\n"
                "Example: /addfav UNIF001")
            return
        
        vessel_code = parts[1].upper()  # Convert to uppercase
        
        with create_client() as client:
            # Get vessel data to verify the code and get the name
            vessels = parse_vessel_data(client)
            
            # Find the vessel in the list
            vessel = next((v for v in vessels if v['key'] == vessel_code), None)
            
            if vessel:
                # Add to favorites
                add_favorite(message.chat.id, vessel['key'], vessel['display_name'])
                bot.reply_to(message, 
                    f"✅ Added *{escape_markdown_v2(vessel['display_name'])}* to favorites\\!\n"
                    f"Use /check\\_favorite to see the schedule\\.",
                    parse_mode='MarkdownV2')
            else:
                bot.reply_to(message, 
                    f"❌ Vessel code *{escape_markdown_v2(vessel_code)}* not found\\.\n"
                    f"Use /vessels to see available vessels\\.",
                    parse_mode='MarkdownV2')
    
    except Exception as e:
        print(f"Error in add_favorite_command: {e}")
        bot.reply_to(message, "❌ Error adding favorite. Please try again.")

def reset_custom_date_range(user_id):
    """Reset custom date range for a user"""
    if user_id in user_preferences:
        if 'date_range' in user_preferences[user_id]:
            del user_preferences[user_id]['date_range']
    if user_id in user_states:
        if 'date_range' in user_states[user_id]:
            del user_states[user_id]['date_range']

@bot.callback_query_handler(func=lambda call: call.data == "settings_time_offset")
def handle_time_offset_menu(call):
    """Show time offset selection menu"""
    keyboard = telebot.types.InlineKeyboardMarkup()
    
    user_id = call.message.chat.id
    prefs = get_user_preferences(user_id)
    current_offset = prefs.get('time_offset', DEFAULT_TIME_OFFSET)
    
    # Add offset buttons in rows of 3
    offsets = list(range(-10, 11))  # -10 to +10
    for i in range(0, len(offsets), 3):
        row = []
        for offset in offsets[i:i+3]:
            offset_text = f"+{offset}" if offset >= 0 else str(offset)
            selected = '✅ ' if offset == current_offset else ''
            row.append(
                telebot.types.InlineKeyboardButton(
                    f"{selected}{offset_text}",
                    callback_data=f"offset_{offset}"
                )
            )
        keyboard.row(*row)
    
    keyboard.row(
        telebot.types.InlineKeyboardButton("🔙 Back to Settings", callback_data="menu_settings")
    )
    
    current_offset_text = f"+{current_offset}" if current_offset >= 0 else str(current_offset)
    escaped_offset_text = escape_markdown_v2(current_offset_text)
    
    message_text = (
        "🕒 *Time Offset Settings*\n"
        f"Current offset: {escaped_offset_text} hours\n\n"
        "Select time offset:"
    )
    
    bot.edit_message_text(
        message_text,
        chat_id=call.message.chat.id,
        message_id=call.message.message_id,
        reply_markup=keyboard,
        parse_mode='MarkdownV2'
    )

@bot.callback_query_handler(func=lambda call: call.data.startswith("offset_"))
def handle_offset_selection(call):
    """Handle time offset selection"""
    try:
        user_id = call.message.chat.id
        offset = int(call.data.split('_')[1])
        
        # Save the selection
        prefs = get_user_preferences(user_id)
        prefs['time_offset'] = offset
        save_user_preferences(user_id, prefs)
        
        # Show confirmation and return to offset menu
        offset_text = f"+{offset}" if offset >= 0 else str(offset)
        bot.answer_callback_query(
            call.id,
            f"✅ Time offset set to {offset_text} hours",
            show_alert=True
        )
        handle_time_offset_menu(call)
    except Exception as e:
        print(f"DEBUG: Error setting time offset: {str(e)}")
        bot.answer_callback_query(
            call.id,
            "⚠️ Error updating time offset",
            show_alert=True
        )

def main():
    """Start the bot."""
    if not TELEGRAM_TOKEN:
        print("Please set the TELEGRAM_TOKEN environment variable")
        return

    print("Starting bot...")
    setup_menu_commands()  # Setup menu commands
    bot.infinity_polling()

if __name__ == '__main__':
    main() 