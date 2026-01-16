import httpx
from selectolax.parser import HTMLParser
from dataclasses import dataclass, field
from rich import print
import json
from datetime import datetime, timedelta
import time
import re


def get_current_date():
    """Get current date in ISO format"""
    current_time = datetime(2025, 2, 9, 13, 23, 8)  # Using the provided time
    return current_time.isoformat()


def parse_vessel_data(raw_data):
    """Parse the raw vessel data into a clean format"""
    # Extract the JSON string from the 'd' field
    json_str = raw_data['d']
    
    # Clean up the malformed JSON string
    json_str = json_str.replace('\r\n', '')
    json_str = re.sub(r'\\r\\n', '', json_str)
    
    # Extract vessel entries using regex
    vessel_entries = re.finditer(r'\(\{\"Key\"\s*:\s*\"([^\"]+)\",\s*\"Value\"\s*:\s*\[(\"[^\"]+\",\s*\"[^\"]+\")\]\}\)', json_str)
    
    vessels = []
    for entry in vessel_entries:
        key = entry.group(1)
        values = re.findall(r'\"([^\"]+)\"', entry.group(2))
        if values:
            vessels.append({
                'key': key,
                'name': values[0],
                'display_name': values[1] if len(values) > 1 else values[0]
            })
    
    return vessels


def parse_schedule_data(raw_data):
    """Parse the raw schedule data into a clean format"""
    try:
        # Extract port calls using regex
        port_calls = []
        
        # First try to extract the 'd' field from the response
        try:
            data = json.loads(raw_data)
            data_str = data.get('d', raw_data)
        except:
            data_str = raw_data
        
        # Clean up the data first
        data_str = data_str.replace('\\r\\n', '').replace('\r\n', '')
        
        # Extract port information using a more specific pattern
        port_pattern = r'\{\"PortCode\"\s*:\s*\"([^\"]+)\",\s*\"PortName\"\s*:\s*\"([^\"]+)\",\s*\"PortCallId\"\s*:\s*\"?(\d+)\"?,\s*\"ArrivalDate\"\s*:\s*\"([^\"]+)\",\s*\"ArrivalTime\"\s*:\s*\"([^\"]+)\",\s*\"SailingDate\"\s*:\s*\"([^\"]+)\",\s*\"SailingTime\"\s*:\s*\"([^\"]+)\".*?\"TypeDescription\"\s*:\s*\"([^\"]*)\",\s*\"Terminals\"\s*:\s*\[(.*?)\]'
        
        for match in re.finditer(port_pattern, data_str):
            port_code, port_name, port_call_id, arrival_date, arrival_time, sailing_date, sailing_time, type_desc, terminals_str = match.groups()
            
            # Skip if any of the required fields are missing
            if not all([port_code, port_name, arrival_date, arrival_time, sailing_date, sailing_time]):
                continue
            
            # Parse terminals
            terminals = []
            terminal_pattern = r'\{\"Code\"\s*:\s*\"([^\"]+)\",\s*\"Name\"\s*:\s*\"([^\"]+)\",\s*\"ArrivalDate\"\s*:\s*\"([^\"]+)\",\s*\"ArrivalTime\"\s*:\s*\"([^\"]+)\",\s*\"DepartureDate\"\s*:\s*\"([^\"]+)\",\s*\"DepartureTime\"\s*:\s*\"([^\"]+)\"'
            
            for terminal_match in re.finditer(terminal_pattern, terminals_str):
                code, name, t_arrival_date, t_arrival_time, t_departure_date, t_departure_time = terminal_match.groups()
                terminals.append({
                    'code': code,
                    'name': name,
                    'arrival': f"{t_arrival_date} {t_arrival_time}",
                    'departure': f"{t_departure_date} {t_departure_time}"
                })
            
            # Create a clean port call entry
            port_call = {
                'port_code': port_code,
                'port_name': port_name,
                'port_call_id': port_call_id,
                'arrival': f"{arrival_date} {arrival_time}",
                'departure': f"{sailing_date} {sailing_time}",
                'type': type_desc,
                'terminals': terminals
            }
            
            port_calls.append(port_call)
        
        return port_calls
    except Exception as e:
        print(f"[red]Error parsing schedule data: {str(e)}[/red]")
        return []


def get_vessel_schedules(client, vessel_key, date_range=None, cookies=None):
    """Get schedules for a specific vessel"""
    try:
        # First establish a session by visiting the main page
        main_page_url = 'https://schedule.unifeeder.com/Softship.Schedule/default.aspx'
        main_page_response = client.get(main_page_url)
        
        if main_page_response.status_code != 200:
            print(f"Error accessing main page: {main_page_response.status_code}")
            return None
            
        # Get ASP.NET session cookie
        cookies = main_page_response.cookies
        
        ajax_url = 'https://schedule.unifeeder.com/Softship.Schedule/WebServices/VoyageInfoService.asmx/GetVoyagesByVesselAndDepartureDateSpan'
        
        # Use current date
        current_date = datetime.now()
        
        if date_range:
            # Convert date strings to datetime objects
            start_date = datetime.strptime(date_range['start'], '%d/%m/%Y')
            end_date = datetime.strptime(date_range['end'], '%d/%m/%Y')
            
            # Calculate days for API
            days_from = (start_date - current_date).days
            days_to = (end_date - current_date).days + 1  # Add 1 to include the end date
            
            print(f"Debug - Dates: start={start_date}, end={end_date}, current={current_date}")
            print(f"Debug - Date params: days_from={days_from}, days_to={days_to}")
        else:
            # Default to 7 days range
            days_from = 0
            days_to = 7
        
        # Format dates for API
        start_str = current_date.strftime('%m/%d/%Y')
        
        data = {
            'vesselCode': vessel_key,
            'departureDate': start_str,
            'daysFrom': str(days_from),  # Allow negative days to get past schedules
            'daysTo': str(days_to),      # Keep days_to as is
            'onlyActiveVoyages': 'true',
            'dateFormat': 'dd-MMM-yyyy',
            'includeTerminals': 'true',
            'useEtBandEtd': 'true',
            'service': ''
        }
        
        print(f"Debug - API request data: {data}")
        
        headers = {
            'Content-Type': 'application/json; charset=UTF-8',
            'Origin': 'https://schedule.unifeeder.com',
            'Referer': 'https://schedule.unifeeder.com/Softship.Schedule/default.aspx',
            'X-Requested-With': 'XMLHttpRequest',
            'User-Agent': 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36'
        }
        
        # Make the API request with cookies from the main page
        response = client.post(
            ajax_url,
            json=data,
            headers=headers,
            cookies=cookies,
            timeout=30.0
        )
        
        if response.status_code == 200:
            try:
                json_data = response.json()
                schedule_data = parse_schedule_data(json_data['d'])
                print(f"Debug - Raw schedule count: {len(schedule_data)}")
                
                # Filter results by actual date range
                filtered_schedules = []
                start_date = datetime.strptime(date_range['start'], '%d/%m/%Y') if date_range else current_date
                end_date = datetime.strptime(date_range['end'], '%d/%m/%Y') if date_range else current_date + timedelta(days=7)
                
                for schedule in schedule_data:
                    arrival = datetime.strptime(schedule['arrival'], '%d-%b-%Y %H:%M')
                    departure = datetime.strptime(schedule['departure'], '%d-%b-%Y %H:%M')
                    
                    # Include schedule if any part of it falls within our date range
                    if (start_date <= arrival <= end_date or 
                        start_date <= departure <= end_date or
                        (arrival <= start_date and departure >= end_date)):
                        filtered_schedules.append(schedule)
                
                print(f"Debug - Filtered schedule count: {len(filtered_schedules)}")
                return filtered_schedules
                
            except Exception as e:
                print(f"Error parsing schedule data: {str(e)}")
                return None
        else:
            print(f"Error getting schedules: {response.status_code}")
            print(f"Response content: {response.text}")
            return None
            
    except Exception as e:
        print(f"Error in get_vessel_schedules: {str(e)}")
        return None


def main():
    headers = {
        'accept': 'application/json, text/javascript, */*; q=0.01',
        'accept-language': 'en-US,en;q=0.5',
        'content-type': 'application/json; charset=UTF-8',
        'origin': 'https://schedule.unifeeder.com',
        'referer': 'https://schedule.unifeeder.com/Softship.Schedule/default.aspx',
        'user-agent': 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/132.0.0.0 Safari/537.36',
        'x-requested-with': 'XMLHttpRequest'
    }

    with httpx.Client(follow_redirects=True, max_redirects=5, timeout=30.0) as client:
        # First establish valid session
        main_url = 'https://schedule.unifeeder.com/Softship.Schedule/default.aspx'
        client.headers.update(headers)
        
        # Get initial session cookies
        try:
            response = client.get(main_url)
            if response.status_code != 200:
                print(f"[red]Initial session failed: {response.status_code}[/red]")
                return
        except Exception as e:
            print(f"[red]Session setup error: {str(e)}[/red]")
            return

        # Now make authenticated requests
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
            
            print("[green]Successfully fetched vessel data:[/green]")
            print("\n[bold]Available Vessels:[/bold]")
            for vessel in vessels:
                if vessel['key'] != 'head':  # Skip the header entry
                    print(f"- {vessel['display_name']} (Key: {vessel['key']})")
            
            # Example: Get schedules for AKACIA
            test_vessel = next((v for v in vessels if v['key'] == 'AKACIA'), None)
            if test_vessel:
                print(f"\n[bold]Getting schedules for {test_vessel['display_name']}:[/bold]")
                schedules = get_vessel_schedules(client, test_vessel['key'])
                if schedules:
                    print("\n[bold]Schedule found:[/bold]")
                    for port_call in schedules:
                        print(f"\n[bold]Port: {port_call['port_name']} ({port_call['port_code']})[/bold]")
                        print(f"  Port Call ID: {port_call['port_call_id']}")
                        print(f"  Port Arrival: {port_call['arrival']}")
                        print(f"  Port Departure: {port_call['departure']}")
                        if port_call['type']:
                            print(f"  Operation Type: {port_call['type']}")
                        
                        if port_call['terminals']:
                            print("\n  [bold]Terminals:[/bold]")
                            for terminal in port_call['terminals']:
                                print(f"    • {terminal['name']} ({terminal['code']})")
                                print(f"      Terminal Arrival: {terminal['arrival']}")
                                print(f"      Terminal Departure: {terminal['departure']}")
        else:
            print(f"[red]Error: {response.status_code}[/red]")
            print(response.text)


if __name__ == "__main__": 
    main()