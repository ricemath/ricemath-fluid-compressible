% Made by r/tools/generate.py. Do not edit.
\name{fanno_total_pressure_ratio}
\alias{fanno_total_pressure_ratio}
\alias{fanno_total_pressure_ratio_f32}
\title{fanno total pressure ratio}
\description{Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with friction. It shows how much pressure friction has taken.}
\usage{
fanno_total_pressure_ratio(gamma, mach)
fanno_total_pressure_ratio_f32(gamma, mach)
}
\arguments{
\item{gamma}{(no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.}
\item{mach}{(no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.}
}
\value{The ratio p0/p0*, the stagnation pressure over that at Mach 1 (no unit).}
