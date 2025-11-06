"use client";

import { TrendingUp, Monitor, Laptop, Server } from "lucide-react";
import {
	Label,
	PolarGrid,
	PolarRadiusAxis,
	RadialBar,
	RadialBarChart,
} from "recharts";

import {
	Card,
	CardContent,
	CardDescription,
	CardFooter,
	CardHeader,
	CardTitle,
} from "@/components/ui/card";
import { ChartConfig, ChartContainer } from "@/components/ui/chart";

export const description = "A radial chart with text";

interface SystemInfo {
	device_name: string;
	device_type: string;
	last_scan_date: string;
}

interface SecurityResult {
	name: string;
	status: string;
	value: string;
	is_secure: boolean;
}

interface ScanData {
	total_checks: number;
	secure_count: number;
	insecure_count: number;
	results: SecurityResult[];
}

interface ChartRadialTextProps {
	systemInfo?: SystemInfo | null;
	scanData?: ScanData | null;
}

const chartConfig = {
	visitors: {
		label: "Security",
	},
	safari: {
		label: "Secure",
		color: "#22c55e",
	},
} satisfies ChartConfig;

export function ChartRadialText({
	systemInfo,
	scanData,
}: ChartRadialTextProps) {
	// Calculate security percentage
	const securityPercentage = scanData?.total_checks
		? Math.round((scanData.secure_count / scanData.total_checks) * 100)
		: 0;

	// Calculate the end angle based on percentage (full circle = 360 degrees)
	const maxAngle = 270; // Maximum arc length
	const startAngle = 90; // Start from top (90 degrees)
	const endAngle =
		startAngle + Math.max(10, (securityPercentage / 100) * maxAngle); // Minimum 10 degrees for visibility

	const chartData = [
		{ browser: "safari", visitors: 100, fill: "var(--color-safari)" },
	];

	// Format last scan date
	const formatDate = (dateString: string | undefined) => {
		if (!dateString) return "Never scanned";
		try {
			const date = new Date(dateString);
			return date.toLocaleDateString() + " " + date.toLocaleTimeString();
		} catch {
			return "Invalid date";
		}
	};

	// Get device icon
	const getDeviceIcon = (deviceType: string) => {
		const type = deviceType.toLowerCase();
		if (type.includes("laptop") || type.includes("notebook")) {
			return <Laptop className="h-4 w-4" />;
		} else if (type.includes("server")) {
			return <Server className="h-4 w-4" />;
		} else {
			return <Monitor className="h-4 w-4" />;
		}
	};

	return (
		<Card className="flex flex-col max-w-lg xl:max-w-xl">
			<CardHeader className="items-center pb-0">
				<CardTitle className="flex items-center gap-2">
					{systemInfo && getDeviceIcon(systemInfo.device_type)}
					{systemInfo?.device_name || "Unknown Device"}
				</CardTitle>
				<CardDescription>
					Last Scan: {formatDate(systemInfo?.last_scan_date)}
				</CardDescription>
			</CardHeader>
			<CardContent className="flex-1 pb-0">
				<ChartContainer
					config={chartConfig}
					className="mx-auto aspect-square max-h-[250px]"
				>
					<RadialBarChart
						data={chartData}
						startAngle={startAngle}
						endAngle={endAngle}
						innerRadius={80}
						outerRadius={110}
					>
						<PolarGrid
							gridType="circle"
							radialLines={false}
							stroke="none"
							className="first:fill-muted last:fill-background"
							polarRadius={[86, 74]}
						/>
						<RadialBar dataKey="visitors" background cornerRadius={10} />
						<PolarRadiusAxis tick={false} tickLine={false} axisLine={false}>
							<Label
								content={({ viewBox }) => {
									if (viewBox && "cx" in viewBox && "cy" in viewBox) {
										return (
											<text
												x={viewBox.cx}
												y={viewBox.cy}
												textAnchor="middle"
												dominantBaseline="middle"
											>
												<tspan
													x={viewBox.cx}
													y={viewBox.cy}
													className="fill-foreground text-4xl font-bold"
												>
													{securityPercentage}%
												</tspan>
												<tspan
													x={viewBox.cx}
													y={(viewBox.cy || 0) + 24}
													className="fill-muted-foreground"
												>
													Secure
												</tspan>
											</text>
										);
									}
								}}
							/>
						</PolarRadiusAxis>
					</RadialBarChart>
				</ChartContainer>
			</CardContent>
			<CardFooter className="flex-col gap-2 text-sm">
				<div className="flex items-center gap-2 leading-none font-medium">
					{scanData ? (
						<>
							Security Status <TrendingUp className="h-4 w-4" />
						</>
					) : (
						"No scan data available"
					)}
				</div>
				<div className="text-muted-foreground leading-none">
					{scanData
						? `${scanData.secure_count} secure, ${scanData.insecure_count} insecure settings`
						: "Run a security scan to see results"}
				</div>
			</CardFooter>
		</Card>
	);
}
