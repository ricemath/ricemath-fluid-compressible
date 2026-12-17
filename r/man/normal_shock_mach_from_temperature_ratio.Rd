% Made by r/tools/generate.py. Do not edit.
\name{normal_shock_mach_from_temperature_ratio}
\alias{normal_shock_mach_from_temperature_ratio}
\alias{normal_shock_mach_from_temperature_ratio_f32}
\title{normal shock mach from temperature ratio}
\description{Tells you how fast the flow was before a straight shock, when you know the temperature jump.}
\usage{
normal_shock_mach_from_temperature_ratio(gamma, ratio)
normal_shock_mach_from_temperature_ratio_f32(gamma, ratio)
}
\arguments{
\item{gamma}{(no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.}
\item{ratio}{(no unit): T2/T1, the temperature after the shock over that before it (absolute temperatures). It is finite and at least 1.}
}
\value{The Mach number before the shock (no unit), at least 1.}
