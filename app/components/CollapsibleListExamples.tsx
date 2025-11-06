import React from "react";
import {
	Shield,
	AlertTriangle,
	CheckCircle,
	Settings,
	Network,
	Users,
	FileText,
	UserCheck,
	Activity,
	Database,
	Wifi,
} from "lucide-react";
import CollapsibleList, { ListItem } from "./CollapsibleList";

// Example 1: Security Features List
export function SecurityFeaturesList() {
	const features: ListItem[] = [
		{
			id: "firewall",
			name: "Windows Firewall",
			status: "active",
			description:
				"Network protection is active and monitoring all connections",
			icon: Shield,
		},
		{
			id: "defender",
			name: "Windows Defender",
			status: "active",
			description: "Real-time protection is enabled and up to date",
			icon: CheckCircle,
		},
		{
			id: "updates",
			name: "Windows Updates",
			status: "warning",
			description: "Some updates are pending installation",
			icon: AlertTriangle,
		},
	];

	return (
		<CollapsibleList
			title="Security Features"
			subtitle={`${features.length} features monitored`}
			items={features}
			headerIcon={Shield}
			defaultExpanded={true}
			onItemClick={(item) =>
				console.log("Security feature clicked:", item.name)
			}
		/>
	);
}

// Example 2: System Services List (without descriptions, custom colors)
export function SystemServicesList() {
	const services: ListItem[] = [
		{
			id: "service1",
			name: "Windows Audio Service",
			status: "active",
			icon: Activity,
		},
		{
			id: "service2",
			name: "DHCP Client",
			status: "active",
			icon: Network,
		},
		{
			id: "service3",
			name: "Print Spooler",
			status: "inactive",
			icon: FileText,
		},
	];

	const customColors = {
		active: {
			icon: "text-blue-400",
			badge: "bg-blue-500/20 text-blue-300",
			border: "border-blue-500/30 hover:border-blue-500/50",
		},
	};

	return (
		<CollapsibleList
			title="System Services"
			subtitle="Essential Windows services"
			items={services}
			headerIcon={Settings}
			allowItemExpansion={false}
			customStatusColors={customColors}
			onItemClick={(item) => console.log("Service clicked:", item.name)}
		/>
	);
}

// Example 3: Network Connections List (minimal configuration)
export function NetworkConnectionsList() {
	const connections: ListItem[] = [
		{
			id: "wifi",
			name: "Wi-Fi Connection",
			status: "active",
			description: "Connected to home network with strong signal",
			icon: Wifi,
		},
		{
			id: "ethernet",
			name: "Ethernet",
			status: "inactive",
			description: "Cable not connected",
			icon: Network,
		},
	];

	return (
		<CollapsibleList
			title="Network Connections"
			items={connections}
			headerIcon={Network}
			showStatusBadges={false}
			className="max-w-md"
		/>
	);
}

// Example 4: User Accounts List (custom styling)
export function UserAccountsList() {
	const users: ListItem[] = [
		{
			id: "admin",
			name: "Administrator",
			status: "active",
			description: "Full system access with administrative privileges",
			icon: UserCheck,
			customData: { lastLogin: "2024-01-15", permissions: "admin" },
		},
		{
			id: "guest",
			name: "Guest Account",
			status: "inactive",
			description: "Limited access account for temporary users",
			icon: Users,
			customData: { lastLogin: "never", permissions: "guest" },
		},
	];

	const handleUserClick = (item: ListItem) => {
		console.log("User clicked:", item.name, "Data:", item.customData);
		// Access custom data for additional logic
	};

	return (
		<CollapsibleList
			title="User Accounts"
			items={users}
			headerIcon={Users}
			onItemClick={handleUserClick}
			itemClassName="hover:bg-slate-700/20"
			headerClassName="bg-slate-800/20"
		/>
	);
}

// Example 5: Database Status List (info status type)
export function DatabaseStatusList() {
	const databases: ListItem[] = [
		{
			id: "main_db",
			name: "Main Database",
			status: "info",
			description: "Primary application database - operational",
			icon: Database,
		},
		{
			id: "backup_db",
			name: "Backup Database",
			status: "warning",
			description: "Backup sync is 2 hours behind",
			icon: Database,
		},
	];

	return (
		<CollapsibleList
			title="Database Status"
			subtitle="2 databases monitored"
			items={databases}
			headerIcon={Database}
			defaultExpanded={true}
			onHeaderClick={() =>
				console.log("Database header clicked - refresh status")
			}
		/>
	);
}

// Example usage in a parent component
export function ExampleUsage() {
	return (
		<div className="space-y-6 p-6">
			<SecurityFeaturesList />
			<SystemServicesList />
			<NetworkConnectionsList />
			<UserAccountsList />
			<DatabaseStatusList />
		</div>
	);
}
