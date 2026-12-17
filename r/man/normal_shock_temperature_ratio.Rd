% Made by r/tools/generate.py. Do not edit.
\name{normal_shock_temperature_ratio}
\alias{normal_shock_temperature_ratio}
\alias{normal_shock_temperature_ratio_f32}
\title{normal shock temperature ratio}
\description{Tells you how much hotter the gas gets across a straight shock. Use absolute temperatures with the result.}
\usage{
normal_shock_temperature_ratio(gamma, mach)
normal_shock_temperature_ratio_f32(gamma, mach)
}
\arguments{
\item{gamma}{(no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.}
\item{mach}{(no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.}
}
\value{The ratio T2/T1, the temperature after the shock over the temperature before it (no unit).}
